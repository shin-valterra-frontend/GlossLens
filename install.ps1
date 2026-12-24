# Cài GlossLens: tải Python, thư viện, model và Ollama vào chính thư mục này, rồi tạo lối tắt.
# Bị ngắt giữa chừng thì chạy lại, phần đã tải xong được giữ.   -Yes: không hỏi   -NoShortcut: không tạo lối tắt
param([switch]$Yes, [switch]$NoShortcut)
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# Windows' own copies: Git brings a tar that takes D: for a computer name.
$Tar = "$env:SystemRoot\System32\tar.exe"; $Curl = "$env:SystemRoot\System32\curl.exe"
$R = $PSScriptRoot; Set-Location -LiteralPath $R; $T = Join-Path $R 'tai-ve'; New-Item -ItemType Directory -Force $T | Out-Null
$OllamaVer = 'v0.40.25'; $OllamaSha = '200af8fb0c11526e1f35fff6302edd18908e571da77d30a228eeed49a73b0ec1'; $Mt = 'gemma4:12b'; $Small = 'glosslens-index'

function Stop-With($m) { Write-Host "`n$m" -ForegroundColor Yellow; exit 1 }
function Step($n, $m) { Write-Host "`n[$n/7] $m" -ForegroundColor Cyan }
function Run { $exe = $args[0]; $rest = @($args | Select-Object -Skip 1); $old = $ErrorActionPreference; $ErrorActionPreference = 'Continue'; & $exe @rest; $c = $LASTEXITCODE; $ErrorActionPreference = $old; if ($c -ne 0) { Stop-With "Lỗi khi chạy $(Split-Path $exe -Leaf). Kiểm tra mạng rồi chạy lại install.cmd, phần đã tải được giữ." } }
function Get-File($url, $to, $sha) {
    if (-not (Test-Path -LiteralPath $to)) { Run $Curl -L --fail --retry 5 --retry-delay 3 -C - --progress-bar -o "$to.part" $url; Move-Item -LiteralPath "$to.part" $to }
    if ($sha -and (Get-FileHash -LiteralPath $to -Algorithm SHA256).Hash -ne $sha) { Remove-Item -LiteralPath $to; Stop-With "File tải về bị hỏng: $url. Chạy lại install.cmd." }
}

Write-Host 'GLOSSLENS - cài đặt' -ForegroundColor Cyan
if ([Environment]::OSVersion.Version.Build -lt 22000) { Stop-With 'App cần Windows 11.' }
$gb = 0; try { $gb = [math]::Round((& nvidia-smi.exe --query-gpu=memory.total --format=csv,noheader,nounits | Measure-Object -Maximum).Maximum / 1024) } catch {}
if (-not $gb) { Stop-With 'Không thấy card NVIDIA. Phần nghe của app cần card NVIDIA với driver mới.' }
# Same limit as tier() in workers/mt.py.
if ($gb -lt 11) { Write-Host "Card có $gb GB bộ nhớ: dùng model dịch nhỏ (Index-Translate 2B) để vẫn kịp tiếng." -ForegroundColor Yellow } else { Write-Host "Card NVIDIA ${gb} GB: đủ dùng." }
$free = [math]::Round((Get-Item -LiteralPath $R).PSDrive.Free / 1GB)
if ($free -lt 22 -and -not (Test-Path "$R\models\ollama\manifests")) { Stop-With "Ổ đĩa còn $free GB, cần khoảng 22 GB lúc cài (15 GB sau khi xong)." }
if (-not $Yes) { if ((Read-Host 'Sẽ tải khoảng 14 GB từ python.org (NuGet), PyPI, Hugging Face và Ollama vào thư mục này. Tiếp tục? (c/k)') -notmatch '^[cCyY]') { Stop-With 'Đã dừng.' } }

Step 1 'Python 3.12'
$py = "$R\python\python.exe"
if (-not (Test-Path -LiteralPath $py)) {
    Get-File 'https://api.nuget.org/v3-flatcontainer/python/3.12.10/python.3.12.10.nupkg' "$T\python.zip"
    Run $Tar -xf "$T\python.zip" -C $T tools; Move-Item -LiteralPath "$T\tools" "$R\python"
}
$env:PYTHONNOUSERSITE = '1'; $env:PYTHONUTF8 = '1'; Remove-Item Env:PYTHONHOME, Env:PYTHONPATH -ErrorAction SilentlyContinue
& $py -m pip --version *> $null; if ($LASTEXITCODE -ne 0) { Run $py -m ensurepip }

Step 2 'Thư viện nghe và đọc'
Run $py -m pip install --disable-pip-version-check --no-warn-script-location --no-deps -q -r "$R\requirements.txt" msvc-runtime

Step 3 'Thư viện CUDA cho card NVIDIA (1,2 GB)'
if (-not (Test-Path "$R\cuda\cublas64_12.dll")) {
    Run $py -m pip install --disable-pip-version-check --no-deps -q --upgrade --target "$T\cuda" nvidia-cublas-cu12==12.8.4.1 nvidia-cudnn-cu12==9.19.0.56
    New-Item -ItemType Directory -Force "$R\cuda" | Out-Null
    # cublas64_12.dll goes last: its presence is the sign that this step is complete. (-Include is ignored next to -LiteralPath.)
    Get-ChildItem -LiteralPath "$T\cuda" -Recurse -File | Where-Object { $_.Name -match '^(cublas|cudnn).*\.dll$' } | Sort-Object { $_.Name -eq 'cublas64_12.dll' } | Move-Item -Destination "$R\cuda" -Force
    if (-not (Test-Path "$R\cuda\cublas64_12.dll")) { Stop-With 'Không thấy thư viện CUDA trong gói tải về. Hãy báo lỗi này trên GitHub.' }
}

Step 4 'Model nghe (Whisper) và giọng đọc (VieNeu), 2,4 GB'
Run $py "$R\tools\get_models.py" $(if ($gb -lt 11) { 'small' } else { 'big' })

Step 5 'Ollama, trình chạy model dịch (1,8 GB)'
if (-not (Test-Path "$R\ollama\ollama.exe")) {
    Get-File "https://github.com/ollama/ollama/releases/download/$OllamaVer/ollama-windows-amd64.zip" "$T\ollama.zip" $OllamaSha
    New-Item -ItemType Directory -Force "$T\ollama" | Out-Null; Run $Tar -xf "$T\ollama.zip" -C "$T\ollama"; Move-Item -LiteralPath "$T\ollama" "$R\ollama"
}

Step 6 $(if ($gb -lt 11) { 'Model dịch nhỏ' } else { "Model dịch $Mt (8 GB)" })
$env:OLLAMA_HOST = '127.0.0.1:11539'; $env:OLLAMA_MODELS = "$R\models\ollama"
$srv = Start-Process "$R\ollama\ollama.exe" serve -WindowStyle Hidden -PassThru
try { Start-Sleep 4; if ($gb -lt 11) { Run "$R\ollama\ollama.exe" create $Small -f "$R\models\index.mf" } else { Run "$R\ollama\ollama.exe" pull $Mt } } finally { Stop-Process -Id $srv.Id -Force -ErrorAction SilentlyContinue }

if (-not (Test-Path "$R\bin\glosslens.exe")) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { Stop-With 'Thiếu bin\glosslens.exe. Cài Rust (rustup.rs) rồi chạy lại để tự build.' }
    Run cargo build --release -p app; New-Item -ItemType Directory -Force "$R\bin" | Out-Null; Copy-Item "$R\target\release\glosslens.exe" "$R\bin\"
}

Step 7 'Chạy thử và chuẩn bị model cho card của bạn (1 đến 5 phút, chỉ lần này)'
# The graphics driver compiles the models at their first use. Doing it here keeps the first start short and proves that everything works.
$env:HF_HUB_CACHE = "$R\models\hub"; $env:HF_HUB_OFFLINE = '1'; $ErrorActionPreference = 'Continue'
$out = $null | & $py -X utf8 "$R\workers\speech.py" 2>$null | Out-String
$null | & $py -X utf8 "$R\workers\tts.py" 2>$null | Out-Null; if ($LASTEXITCODE -ne 0) { $out += ' "error": tts.py' }
$ErrorActionPreference = 'Stop'
if ($out -notmatch '"ready"' -or $out -match '"error"') { Write-Host $out; Stop-With 'Model chưa chạy được. Cập nhật driver NVIDIA rồi chạy lại install.cmd; nếu vẫn lỗi, gửi dòng trên lên GitHub.' }
Remove-Item -LiteralPath $T -Recurse -Force
if (-not $NoShortcut) {
    $s = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'GlossLens.lnk'))
    # The copy that was just built or checked: dist first (the one the owner runs), then bin. A shortcut to a missing file shows no icon.
    $exe = @("$R\dist\glosslens.exe", "$R\bin\glosslens.exe") | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if (-not $exe) { Stop-With "Không thấy glosslens.exe để tạo lối tắt." }
    $s.TargetPath = $exe; $s.WorkingDirectory = (Split-Path $exe); $s.IconLocation = "$R\assets\glosslens.ico"; $s.Save()
}
Write-Host "`nXong. Mở GlossLens trên màn hình." -ForegroundColor Green
