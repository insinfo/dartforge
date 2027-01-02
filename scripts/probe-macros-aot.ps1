$ErrorActionPreference = 'Stop'
$raiz = Split-Path -Parent $PSScriptRoot
$caso = Join-Path $raiz 'corpus/macros/411_pedido_independente'
$trabalho = Join-Path $raiz 'target/macros-aot-probe'
$binario = Join-Path $raiz 'target/release/dartforge.exe'
$dart = (Get-Command dart).Source
$entrada = Join-Path $caso 'main.dart'
$executores = Join-Path $caso '.dart_tool/dartforge/macros'
$log = Join-Path $trabalho 'compile-native.txt'

New-Item -ItemType Directory -Force -Path $trabalho | Out-Null
$env:TEMP = $trabalho
$env:TMP = $trabalho
$env:PUB_CACHE = Join-Path $trabalho 'pub-cache'
Push-Location $caso
try {
    & $dart pub get --enforce-lockfile
    if ($LASTEXITCODE -ne 0) { throw 'pub get do caso 411 falhou' }
    & $binario macros $entrada --dart $dart --api (Join-Path $raiz 'packages/macros') `
        --language-version 3.6 --enable-experiment=macros > (Join-Path $trabalho 'macros.txt')
    if ($LASTEXITCODE -ne 0) { throw 'bootstrap do dfexec/1 não foi gerado' }
}
finally {
    Pop-Location
}
# A pasta do executor tem como nome a chave do que ele importa.
$bootstrap = Get-ChildItem -Path (Join-Path $executores '*/bootstrap.dart') |
    Sort-Object LastWriteTime | Select-Object -Last 1 -ExpandProperty FullName
if (!$bootstrap) { throw 'bootstrap do dfexec/1 ausente' }
$pacotes = Join-Path (Split-Path -Parent $bootstrap) 'package_config.json'
if (!(Test-Path -LiteralPath $pacotes)) { throw 'package_config do dfexec/1 ausente' }

& $binario compile-native $bootstrap -o (Join-Path $trabalho 'invalido.exe') `
    --enable-experiment=desconhecido *> (Join-Path $trabalho 'parser.txt')
if ($LASTEXITCODE -eq 0 -or
    -not ([IO.File]::ReadAllText((Join-Path $trabalho 'parser.txt')).Contains('unknown experiment'))) {
    throw 'parser nativo não rejeitou experimento desconhecido'
}

& $binario compile-native $bootstrap -o (Join-Path $trabalho 'executor.exe') `
    --packages $pacotes --sdk $env:DARTFORGE_SDK_LIB `
    --language-version 3.6 --enable-experiment=macros *> $log
$codigo = $LASTEXITCODE
$linhas = @(Get-Content -LiteralPath $log -Encoding utf8)
if ($linhas -match 'experiment_not_enabled_off_by_default') {
    throw 'flag macros não chegou ao loader nativo'
}
Write-Host "Sonda AOT dfexec/1: saída $codigo"
$linhas | Select-Object -First 80 | Write-Host
$resumo = @('### Sonda AOT do bootstrap de macros', '', "Código de saída: $codigo", '', '```text')
$resumo += $linhas | Select-Object -First 80
$resumo += '```'
Add-Content $env:GITHUB_STEP_SUMMARY ($resumo -join "`n") -Encoding utf8
# A sonda mede a lacuna do nativo; só a geração do bootstrap é pré-condição.
exit 0
