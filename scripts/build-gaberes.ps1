$ErrorActionPreference = "Stop"

Write-Host "=========================================================" -ForegroundColor DarkRed
Write-Host "  Building GABERES RUNNER + 7 SCARLETT GDK SHIM DLLs     " -ForegroundColor White
Write-Host "  Target: Lenovo IdeaPad Gaming 3 15ACH6 (RTX 3050 4GB)  " -ForegroundColor Gray
Write-Host "=========================================================" -ForegroundColor DarkRed

cargo build --release --workspace

Copy-Item ".\target\release\xg_xs.dll" ".\target\release\xg.xs.dll" -Force
Copy-Item ".\target\release\xcrdapi.dll" ".\target\release\XCRDAPI.dll" -Force
Copy-Item ".\target\release\acphal.dll" ".\target\release\AcpHal.dll" -Force

$DistDir = ".\dist\gaberes-runner"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

Copy-Item ".\target\release\victory.exe" "$DistDir\victory.exe" -Force
Copy-Item ".\target\release\gaberes.exe" "$DistDir\gaberes.exe" -Force
Copy-Item ".\target\release\xmem.dll" "$DistDir\xmem.dll" -Force
Copy-Item ".\target\release\d3d12_xs.dll" "$DistDir\d3d12_xs.dll" -Force
Copy-Item ".\target\release\chad.dll" "$DistDir\chad.dll" -Force
Copy-Item ".\target\release\xg.xs.dll" "$DistDir\xg.xs.dll" -Force
Copy-Item ".\target\release\XCRDAPI.dll" "$DistDir\XCRDAPI.dll" -Force
Copy-Item ".\target\release\xapu.dll" "$DistDir\xapu.dll" -Force
Copy-Item ".\target\release\AcpHal.dll" "$DistDir\AcpHal.dll" -Force
Copy-Item ".\runner.manifest.json" "$DistDir\runner.manifest.json" -Force
Copy-Item ".\profiles\rtx3050_4gb_60fps.json" "$DistDir\gaberes.config.json" -Force
Copy-Item -Recurse ".\profiles" "$DistDir\profiles" -Force

Write-Host "`n[SUKSES] Build selesai! Binary & 7 DLL Scarlett GDK siap:" -ForegroundColor Green
Write-Host "  Folder : $DistDir"
Write-Host "  DLLs   : xmem.dll, d3d12_xs.dll, chad.dll, xg.xs.dll, XCRDAPI.dll, xapu.dll, AcpHal.dll"
