# Downloads the sherpa-onnx libraries the app links to, into vendor\sherpa\lib.
# Cohere Transcribe 2.0 is not in a sherpa-onnx release yet, and the upstream "nightly" archive is replaced
# every few days. So we keep our own copy of one development build in a release of this repository.
# Once a release newer than 2.0.4 ships, point $url at it, update $sha256 and the crate version in core\Cargo.toml.
$ErrorActionPreference = 'Stop'
$url = 'https://github.com/Kaiak-Lab/Jaseur/releases/download/libs-2026-12-23/sherpa-onnx-windows-x64-2026-12-23.zip'
$sha256 = '1407f626bfcccab8a50d2ff5e4dba21385b9e4cd6448d778f267c2b7f49818ec'
$lib = Join-Path $PSScriptRoot 'vendor\sherpa\lib'
$work = Join-Path $env:TEMP "sherpa-$([guid]::NewGuid())"
New-Item -ItemType Directory -Force $work, $lib | Out-Null

$archive = Join-Path $work 'sherpa.zip'
curl.exe -fsSL -o $archive $url
if ($LASTEXITCODE -ne 0) { throw "Téléchargement impossible : $url" }
if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $sha256) { throw 'Archive différente de celle vérifiée : rien installé.' }
tar.exe -xf $archive -C $work
foreach ($name in 'onnxruntime.dll', 'onnxruntime.lib', 'onnxruntime_providers_shared.dll', 'sherpa-onnx-c-api.dll', 'sherpa-onnx-c-api.lib') {
    Copy-Item (Join-Path $work $name) $lib -Force
}
Remove-Item -Recurse -Force $work
