$ErrorActionPreference = "Stop"

Write-Host "==========================================================" -ForegroundColor Cyan
Write-Host " AUDITORIA FORMAL DE ARQUITECTURA DE PLUGINS DE AUDIO     " -ForegroundColor Cyan
Write-Host "==========================================================" -ForegroundColor Cyan

# 1. VERIFICACION GATE-01: Cero Fugas de Dominio en la Infraestructura Base
Write-Host "`n[1/4] Evaluando GATE-01: Zero Domain Leaks..." -ForegroundColor Yellow
$domainKeywords = "(?i)(tepui|kana|beat[\s_]?surgeon|drumsep|roformer|muscriptor|canaima|joropo|merengue|llanera|bandola|cumaco|quitiplas|furruco|folklore|gran[\s_]?sabana|cañ[oó]n[\s_]?del[\s_]?tepui|webview2_studio|cloudlicense|cloud_license|DEFAULT_CF_EDGE_WORKER_URL|(?<![a-z0-9])cuatro(?![a-z0-9]))"
$leaks = Get-ChildItem -Path "crates/base_plugin_*","crates/dsp_core","crates/studio_bus_comp","packages/base-plugin-ui" -Recurse -Include "*.rs","*.toml","*.tsx","*.ts" | Select-String -Pattern $domainKeywords

if ($leaks) {
    Write-Host "FAILED: Se detectaron fugas de dominio de producto en la plantilla:" -ForegroundColor Red
    $leaks | ForEach-Object { Write-Host " - $($_.Path):$($_.LineNumber) -> $($_.Line.Trim())" -ForegroundColor Red }
    exit 1
} else {
    Write-Host "PASS: Cero fugas de dominio detectadas en la infraestructura base." -ForegroundColor Green
}

# 2. VERIFICACION GATE-02: Seguridad en Tiempo Real (Allocations)
Write-Host "`n[2/4] Evaluando GATE-02: Real-Time Safety & Zero Allocations..." -ForegroundColor Yellow
cargo test -p base_plugin_core --features assert_process_allocs
if ($LASTEXITCODE -ne 0) {
    Write-Host "FAILED: Se detectaron asignaciones en el hilo de audio en tiempo real." -ForegroundColor Red
    exit 1
} else {
    Write-Host "PASS: Cero asignaciones dinamicas confirmadas en el camino del audio." -ForegroundColor Green
}

# 3. VERIFICACION GATE-03: Jerarquia DAG de Crates
Write-Host "`n[3/4] Evaluando GATE-03: Crate Boundaries & Clean DAG..." -ForegroundColor Yellow
$forbiddenCoreDeps = "\b(wry|wgpu|egui|baseview|base_plugin_webview|base_plugin_wgpu_egui|base_plugin_dnd|tepui_synth|plugin_vst|ai_bridge)\b"
foreach ($coreCrate in @("base_plugin_core", "dsp_core")) {
    $coreTree = (cargo tree -p $coreCrate --format "{lib}") -join "`n"
    if ($coreTree -match $forbiddenCoreDeps) {
        Write-Host "FAILED: $coreCrate contiene dependencias ilegales hacia GUI, DnD o producto." -ForegroundColor Red
        exit 1
    }
}
Write-Host "PASS: Jerarquia DAG de crates estricta y limpia (base_plugin_core + dsp_core)." -ForegroundColor Green

# 4. VERIFICACION GATE-04: Suite de Pruebas de Contrato Universal (WebView + Native)
Write-Host "`n[4/4] Evaluando GATE-04: Universal Contract Compliance..." -ForegroundColor Yellow
foreach ($pkgArgs in @(
    @("-p", "base_plugin_core", "--test", "certification_contract"),
    @("-p", "base_plugin_wgpu_egui"),
    @("-p", "base_plugin_dnd"),
    @("-p", "xtask"),
    @("-p", "studio_bus_comp")
)) {
    cargo test @pkgArgs
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: La suite de contrato reporto fallos en: $($pkgArgs -join ' ')" -ForegroundColor Red
        exit 1
    }
}
Write-Host "PASS: Contratos universales WebView + wgpu/egui + DnD + xtask certificados con exito." -ForegroundColor Green

Write-Host "`n==========================================================" -ForegroundColor Green
Write-Host " CERTIFICACION EXITOSA: NIVEL ORO (TEMPLATE CERTIFIED GOLD) " -ForegroundColor Green
Write-Host "==========================================================" -ForegroundColor Green
