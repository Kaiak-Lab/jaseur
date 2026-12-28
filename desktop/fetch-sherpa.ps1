# Downloads the sherpa-onnx libraries the app links to, into vendor\sherpa\lib.
# The "nightly" archive is replaced upstream every few days: once a release newer than 2.0.4 ships,
# point $url at it, update $sha256 and the crate version in core\Cargo.toml.
$ErrorActionPreference = 'Stop'
$url = 'https://github.com/k2-fsa/sherpa-onnx/releases/download/nightly/sherpa-onnx-nightly-windows-x64-shared.tar.bz2'
$sha256 = '38f8b1b6c8062af8d39f7e6b3a8e5490cd1ec9fc2ea5fed55cc84e0ab4c1d98e'  # build of 2026-12-23
$lib = Join-Path $PSScriptRoot 'vendor\sherpa\lib'
$work = Join-Path $env:TEMP "sherpa-$([guid]::NewGuid())"
New-Item -ItemType Directory -Force $work, $lib | Out-Null

$archive = Join-Path $work 'sherpa.tar.bz2'
curl.exe -sSL -o $archive $url
if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $sha256) { throw 'Archive différente de celle vérifiée : rien installé.' }
tar.exe -xf $archive -C $work
foreach ($name in 'onnxruntime.dll', 'onnxruntime.lib', 'onnxruntime_providers_shared.dll', 'sherpa-onnx-c-api.dll', 'sherpa-onnx-c-api.lib') {
    Copy-Item (Join-Path $work "sherpa-onnx-nightly-windows-x64-shared\lib\$name") $lib -Force
}
Remove-Item -Recurse -Force $work
