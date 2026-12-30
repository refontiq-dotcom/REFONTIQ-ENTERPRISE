# Configure l'instance PostgreSQL de test locale du projet, puis migrer et tester.
# Exécution en PowerShell normal : aucun service PostgreSQL système n'est modifié.
$ErrorActionPreference = 'Stop'

$backendPath = $PSScriptRoot
$repoRoot = Split-Path -Parent $backendPath
$pgBin = 'C:\Program Files\PostgreSQL\17\bin'
$pgData = Join-Path $repoRoot 'infrastructure\pg-test\data'
$port = 5434
$database = 'refontiq_enterprise_test'
$role = 'refontiq'
$pgCtl = Join-Path $pgBin 'pg_ctl.exe'
$psql = Join-Path $pgBin 'psql.exe'

foreach ($required in @($pgCtl, $psql, (Join-Path $pgData 'PG_VERSION'))) {
    if (-not (Test-Path -LiteralPath $required)) {
        throw "Prérequis PostgreSQL manquant : $required"
    }
}

$clusterVersion = (Get-Content -LiteralPath (Join-Path $pgData 'PG_VERSION') -Raw).Trim()
if ($clusterVersion -ne '17') {
    throw "La grappe dédiée doit être PostgreSQL 17 (version détectée : $clusterVersion). Aucun changement effectué."
}

$statusOutput = & $pgCtl -D $pgData status 2>&1
$clusterRunning = ($LASTEXITCODE -eq 0)
if (-not $clusterRunning) {
    $listener = $null
    try {
        $listener = New-Object System.Net.Sockets.TcpListener([System.Net.IPAddress]::Loopback, $port)
        $listener.Start()
    }
    catch {
        throw "Le port $port est occupé ; aucun service n'a été arrêté. Libérez ce port ou choisissez-en un explicitement."
    }
    finally {
        if ($listener) { $listener.Stop() }
    }

    $pidFile = Join-Path $pgData 'postmaster.pid'
    if (Test-Path -LiteralPath $pidFile) {
        $postmasterPidText = (Get-Content -LiteralPath $pidFile -TotalCount 1).Trim()
        if ($postmasterPidText -notmatch '^\d+$') {
            throw 'Le fichier postmaster.pid est invalide ; intervention manuelle requise.'
        }
        if (Get-Process -Id ([int]$postmasterPidText) -ErrorAction SilentlyContinue) {
            throw 'Le PID indiqué par postmaster.pid existe encore ; aucun fichier ni serveur modifie.'
        }
        Remove-Item -LiteralPath $pidFile
    }

    Write-Host "Démarrage de l'instance de test dédiée sur 127.0.0.1:$port..."
    $startArguments = @(
        '-D', ('"{0}"' -f $pgData),
        '-o', ('"-p {0} -c listen_addresses=127.0.0.1"' -f $port),
        '-l', ('"{0}"' -f (Join-Path $pgData 'pg-test.log')),
        '-w',
        'start'
    ) -join ' '
    $startProcess = Start-Process -FilePath $pgCtl -ArgumentList $startArguments -PassThru -WindowStyle Hidden `
        -RedirectStandardOutput (Join-Path $pgData 'pgctl-start.out') `
        -RedirectStandardError (Join-Path $pgData 'pgctl-start.err')
    if (-not $startProcess.WaitForExit(45000)) {
        throw 'pg_ctl ne s''est pas terminé dans le délai prévu ; vérifier l''état du serveur avant de relancer.'
    }
    if ($startProcess.ExitCode -ne 0) {
        $startOutput = @()
        foreach ($outputFile in @((Join-Path $pgData 'pgctl-start.out'), (Join-Path $pgData 'pgctl-start.err'))) {
            if (Test-Path -LiteralPath $outputFile) { $startOutput += Get-Content -LiteralPath $outputFile -Raw }
        }
        throw "Échec du démarrage de l'instance dédiée : $startOutput"
    }
}

$serverVersion = & $psql -X -w -h 127.0.0.1 -p $port -U $role -d postgres -v ON_ERROR_STOP=1 -At -c 'SHOW server_version_num;' 2>&1
if ($LASTEXITCODE -ne 0 -or $serverVersion -notmatch '^17') {
    throw "Le serveur sur le port $port n'est pas la grappe PostgreSQL 17 attendue. Aucune base n'a été modifiée. Détail : $serverVersion"
}

$roleCanLogin = & $psql -X -w -h 127.0.0.1 -p $port -U $role -d postgres -v ON_ERROR_STOP=1 -At -c "SELECT rolcanlogin FROM pg_roles WHERE rolname = '$role';" 2>&1
if ($LASTEXITCODE -ne 0) { throw "Impossible de vérifier le rôle applicatif : $roleCanLogin" }
if ($roleCanLogin -ne 't') {
    throw "Le rôle $role existe mais n'autorise pas la connexion. Aucun changement effectué."
}

$dbOwner = & $psql -X -w -h 127.0.0.1 -p $port -U $role -d postgres -v ON_ERROR_STOP=1 -At -c "SELECT pg_get_userbyid(datdba) FROM pg_database WHERE datname = '$database';" 2>&1
if ($LASTEXITCODE -ne 0) { throw "Impossible de vérifier la base : $dbOwner" }
if (-not $dbOwner) {
    & $psql -X -w -h 127.0.0.1 -p $port -U $role -d postgres -v ON_ERROR_STOP=1 -c "CREATE DATABASE $database OWNER $role;" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Échec de création de la base de test.' }
}
elseif ($dbOwner -ne $role) {
    throw "La base $database existe avec un propriétaire différent de $role. Aucun changement effectué."
}

$connectionCheck = & $psql -X -w -h 127.0.0.1 -p $port -U $role -d $database -v ON_ERROR_STOP=1 -At -c 'SELECT 1;' 2>&1
if ($LASTEXITCODE -ne 0 -or $connectionCheck -ne '1') {
    throw "Échec du test de connexion applicative : $connectionCheck"
}

$env:DATABASE_URL = "postgres://$role@127.0.0.1:$port/$database"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\scoop\apps\mingw\current\bin;$env:Path"
$sqlx = Get-Command sqlx -ErrorAction SilentlyContinue
if (-not $sqlx) {
    throw 'sqlx-cli est absent. Installez-le séparément après autorisation, puis relancez ce script.'
}

Push-Location $backendPath
try {
    Write-Host 'Application des migrations SQLx...'
    & $sqlx.Source migrate run --source (Join-Path $backendPath 'migrations')
    if ($LASTEXITCODE -ne 0) { throw 'Les migrations SQLx ont échoué.' }

    Write-Host 'Compilation du backend...'
    & cargo +stable-x86_64-pc-windows-gnu build
    if ($LASTEXITCODE -ne 0) { throw 'La compilation du backend a échoué.' }

    Write-Host 'Exécution des tests Rust...'
    & cargo +stable-x86_64-pc-windows-gnu test
    if ($LASTEXITCODE -ne 0) { throw 'Les tests Rust ont échoué.' }
}
finally {
    Pop-Location
}

Write-Host 'Base de test prête et tests réussis.' -ForegroundColor Green
Write-Host "DATABASE_URL=$env:DATABASE_URL"
