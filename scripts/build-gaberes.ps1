$ErrorActionPreference = "Stop"

Write-Host "=========================================================" -ForegroundColor DarkRed
Write-Host "  Building GABERES RUNNER + 7 SCARLETT GDK SHIM DLLs     " -ForegroundColor White
Write-Host "  Target: Lenovo IdeaPad Gaming 3 15ACH6 (RTX 3050 4GB)  " -ForegroundColor Gray
Write-Host "=========================================================" -ForegroundColor DarkRed

cargo build --release --workspace

$RelDir = Get-ChildItem -Path ".\target" -Recurse -Filter "victory.exe" | Sort-Object LastWriteTime -Descending | Select-Object -First 1 -ExpandProperty DirectoryName

Copy-Item "$RelDir\xg_xs.dll" "$RelDir\xg.xs.dll" -Force
Copy-Item "$RelDir\xcrdapi.dll" "$RelDir\XCRDAPI.dll" -Force
Copy-Item "$RelDir\acphal.dll" "$RelDir\AcpHal.dll" -Force

$DistDir = ".\dist\gaberes-runner"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

Copy-Item "$RelDir\victory.exe" "$DistDir\victory.exe" -Force
Copy-Item "$RelDir\gaberes.exe" "$DistDir\gaberes.exe" -Force
Copy-Item "$RelDir\xmem.dll" "$DistDir\xmem.dll" -Force
Copy-Item "$RelDir\d3d12_xs.dll" "$DistDir\d3d12_xs.dll" -Force
Copy-Item "$RelDir\chad.dll" "$DistDir\chad.dll" -Force
Copy-Item "$RelDir\xg.xs.dll" "$DistDir\xg.xs.dll" -Force
Copy-Item "$RelDir\XCRDAPI.dll" "$DistDir\XCRDAPI.dll" -Force
Copy-Item "$RelDir\xapu.dll" "$DistDir\xapu.dll" -Force
Copy-Item "$RelDir\AcpHal.dll" "$DistDir\AcpHal.dll" -Force
Copy-Item ".\runner.manifest.json" "$DistDir\runner.manifest.json" -Force
Copy-Item ".\profiles\rtx3050_4gb_60fps.json" "$DistDir\gaberes.config.json" -Force
Copy-Item -Recurse ".\profiles" "$DistDir\profiles" -Force

Write-Host "`n[SUKSES] Build selesai! Binary & 7 DLL Scarlett GDK siap:" -ForegroundColor Green
Write-Host "  Folder : $DistDir"
Write-Host "  DLLs   : xmem.dll, d3d12_xs.dll, chad.dll, xg.xs.dll, XCRDAPI.dll, xapu.dll, AcpHal.dll"
