# Vigia e limpa o lixo de build do DartForge.
#
# Por que existe: em um dia de trabalho com vários agentes o `target/` chegou a
# 38 GB (21 GB de `debug/deps` + 8 GB de compilação incremental) — tudo
# recriável, nada de código. O Cargo nunca apaga versões antigas sozinho.
#
#   pwsh scripts/clean.ps1              # só relata o que ocupa espaço
#   pwsh scripts/clean.ps1 -Clean      # apaga o lixo seguro
#   pwsh scripts/clean.ps1 -Clean -All  # também o release e o cache de oráculos
#
# O que é seguro apagar, e o custo de recriar:
#   target/debug            cache de build de desenvolvimento  (~10 min)
#   target/*/incremental    compilação incremental             (~5 min)
#   target-*                sobras de experimentos             (nada)
#   target/tmp-*, target/scratch-*  temporários de testes e scripts (nada)
#   %TEMP%\dartforge-* etc. sobras antigas no C: (nada; não rode com testes em curso)
#   target/differential/nativo  executáveis e .ll do corpus nativo (nada; sempre)
#   target/native_cache/dartforge_runtime_*.lib  .lib antigas do runtime, fora
#                           as 2 mais recentes                (nada; sempre)
#   target/native_cache/obj cache de objeto do backend nativo (Clang de novo; só -All;
#                           já se poda sozinho no teto de DARTFORGE_CACHE_OBJ_MB, 256 MB)
#   target/differential      cache dos oráculos do harness      (~10 min de `dart run`)
#   target/release          binários usados para medir         (~5 min)
param([switch]$Clean, [switch]$All, [int]$AlertGB = 15)

$raiz = Split-Path -Parent $PSScriptRoot
function Tamanho($p) {
  if (-not (Test-Path $p)) { return 0 }
  ((Get-ChildItem $p -Recurse -File -Force -EA SilentlyContinue) | Measure-Object -Sum Length).Sum / 1GB
}

$alvos = @()
$alvos += [pscustomobject]@{ Caminho = "$raiz\target\debug"; Quando = 'sempre' }
$alvos += Get-ChildItem $raiz -Directory -Filter 'target-*' -EA SilentlyContinue |
  ForEach-Object { [pscustomobject]@{ Caminho = $_.FullName; Quando = 'sempre' } }
$alvos += Get-ChildItem "$raiz\.claude\worktrees" -Directory -EA SilentlyContinue |
  ForEach-Object { [pscustomobject]@{ Caminho = "$($_.FullName)\target"; Quando = 'sempre' } }
$alvos += [pscustomobject]@{ Caminho = "$raiz\target\release\incremental"; Quando = 'sempre' }
# Temporários (regra: no D:, em target/tmp-* e target/scratch-*; ESTADO.md §3.1).
$alvos += Get-ChildItem "$raiz\target" -Directory -EA SilentlyContinue |
  Where-Object { $_.Name -like 'tmp-*' -or $_.Name -like 'scratch-*' } |
  ForEach-Object { [pscustomobject]@{ Caminho = $_.FullName; Quando = 'sempre' } }
# Sobras no %TEMP% (C:) de versões antigas dos testes e scripts, que gravavam lá.
$alvos += Get-ChildItem ([IO.Path]::GetTempPath()) -Force -EA SilentlyContinue |
  Where-Object { $_.Name -match '^(dartforge-|dfserve|df-recarga$|lsp-stdout-|verificar-poda-err)' } |
  ForEach-Object { [pscustomobject]@{ Caminho = $_.FullName; Quando = 'sempre' } }
# Com -All o diretório inteiro do harness sai logo abaixo; contar o `nativo`
# à parte somaria o mesmo espaço duas vezes.
if (-not $All) {
  $alvos += [pscustomobject]@{ Caminho = "$raiz\target\differential\native"; Quando = 'sempre' }
}
$alvos += Get-ChildItem "$raiz\target\native_cache" -File -Filter 'dartforge_runtime_*.lib' -EA SilentlyContinue |
  Sort-Object LastWriteTime -Descending | Select-Object -Skip 2 |
  ForEach-Object { [pscustomobject]@{ Caminho = $_.FullName; Quando = 'sempre' } }
# `dartforge\` dentro dela: o cache novo ao lado do que as versões antigas deixaram.
foreach ($d in 'native_cache', 'native_cache\dartforge') {
  $alvos += [pscustomobject]@{ Caminho = "$raiz\target\$d\obj"; Quando = 'tudo' }
}
$alvos += [pscustomobject]@{ Caminho = "$raiz\target\differential"; Quando = 'tudo' }
$alvos += [pscustomobject]@{ Caminho = "$raiz\target\release"; Quando = 'tudo' }

$total = 0
foreach ($a in $alvos) {
  $gb = Tamanho $a.Caminho
  if ($gb -le 0) { continue }
  $marca = if ($a.Quando -eq 'tudo' -and -not $All) { '(só com -All)' } else { '' }
  "{0,8:N2} GB  {1} {2}" -f $gb, $a.Caminho.Replace("$raiz\", ''), $marca
  if ($a.Quando -eq 'sempre' -or $All) {
    $total += $gb
    if ($Clean) { Remove-Item $a.Caminho -Recurse -Force -EA SilentlyContinue }
  }
}

$livre = (Get-PSDrive ($raiz.Substring(0, 1))).Free / 1GB
if ($Clean) {
  "--- apagados {0:N2} GB; livre agora: {1:N1} GB" -f $total, ((Get-PSDrive ($raiz.Substring(0, 1))).Free / 1GB)
} else {
  "--- {0:N2} GB de lixo; livre: {1:N1} GB (use -Clean)" -f $total, $livre
  if ($livre -lt $AlertGB) { Write-Warning "menos de $AlertGB GB livres: rode com -Clean" }
}
