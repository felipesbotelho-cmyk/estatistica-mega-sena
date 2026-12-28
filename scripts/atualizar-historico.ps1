# Baixa a planilha oficial da Caixa e gera dados/megasena.tsv.
# Uso: powershell -ExecutionPolicy Bypass -File scripts\atualizar-historico.ps1
# Depois, compile de novo com: cargo build --release
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = 'Tls12'
Add-Type -AssemblyName System.IO.Compression.FileSystem

$url = 'https://servicebus3.caixa.gov.br/portaldeloterias/api/resultados/download?modalidade=Mega-Sena'
$destino = Join-Path (Split-Path $PSScriptRoot) 'dados\megasena.tsv'
$xlsx = [IO.Path]::GetTempFileName()

function Read-Entry($zip, $nome) {
    $leitor = New-Object IO.StreamReader($zip.GetEntry($nome).Open(), [Text.Encoding]::UTF8)
    try { [xml]$leitor.ReadToEnd() } finally { $leitor.Dispose() }
}

# "R$1.234,56" -> 123456 (centavos)
function ConvertTo-Centavos($texto) {
    if ($texto -notmatch '^R\$[\d.]+,\d{2}$') { throw "Valor inesperado: '$texto'" }
    [long]($texto -replace '\D', '')
}

try {
    Invoke-WebRequest $url -OutFile $xlsx -UseBasicParsing -TimeoutSec 60
    $zip = [IO.Compression.ZipFile]::OpenRead($xlsx)
    try {
        $titulos = @((Read-Entry $zip 'xl/sharedStrings.xml').sst.si | ForEach-Object { $_.t })
        $linhas = (Read-Entry $zip 'xl/worksheets/sheet1.xml').worksheet.sheetData.row
    } finally { $zip.Dispose() }

    # Confere a ordem das colunas, para nao gravar dados trocados se a Caixa mudar a planilha.
    $colunas = @($linhas[0].c | ForEach-Object { $titulos[[int]$_.v] })
    $esperadas = '^Concurso$', '^Data', '^Bola1$', '^Bola2$', '^Bola3$', '^Bola4$', '^Bola5$', '^Bola6$',
        '^Ganhadores 6', '^Cidade', '^Rateio 6', '^Ganhadores 5', '^Rateio 5', '^Ganhadores 4', '^Rateio 4'
    for ($i = 0; $i -lt $esperadas.Count; $i++) {
        if ($colunas[$i] -notmatch $esperadas[$i]) { throw "Coluna $i inesperada: '$($colunas[$i])'" }
    }

    $saida = New-Object Collections.Generic.List[string]
    for ($n = 1; $n -lt $linhas.Count; $n++) {
        $v = @($linhas[$n].c | ForEach-Object { [string]$_.v })
        $dezenas = @($v[2..7] | ForEach-Object { [int]$_ } | Sort-Object)
        if ([int]$v[0] -ne $n) { throw "Concurso fora de sequencia na linha ${n}: $($v[0])" }
        if (@($dezenas | Select-Object -Unique).Count -ne 6 -or $dezenas[0] -lt 1 -or $dezenas[5] -gt 60) {
            throw "Dezenas invalidas no concurso $n"
        }
        $cidades = ($v[9] -replace '\s+', ' ').Trim()
        $campos = @($n, $v[1]) + $dezenas + @([int]$v[8], (ConvertTo-Centavos $v[10]), [int]$v[11],
            (ConvertTo-Centavos $v[12]), [int]$v[13], (ConvertTo-Centavos $v[14]), $cidades)
        $saida.Add($campos -join "`t")
    }
    [IO.File]::WriteAllText($destino, ($saida -join "`n") + "`n", (New-Object Text.UTF8Encoding $false))
    "$($saida.Count) concursos gravados em $destino"
} finally { Remove-Item $xlsx -Confirm:$false }
