Write-Host "⚙️ Сборка GOGIK // GEN-01..." -ForegroundColor Cyan
cargo build --release

if ($LASTEXITCODE -eq 0) {
    $destDir = "F:\VST\GOGIK"
    $sourceFile = "target\release\gog_gen_01.dll"
    $destFile = "$destDir\gog_gen_01.vst3"

    New-Item -ItemType Directory -Force -Path $destDir | Out-Null

    # Пытаемся скопировать файл с защитой от блокировки Ableton
    try {
        Copy-Item -Path $sourceFile -Destination $destFile -Force -ErrorAction Stop
        Write-Host "✅ Успешно! Плагин обновлен в: $destFile" -ForegroundColor Green
        Write-Host "👉 Не забудь нажать Rescan в Ableton Live." -ForegroundColor Yellow
    }
    catch {
        Write-Host "❌ Ошибка: Файл заблокирован Ableton Live!" -ForegroundColor Red
        Write-Host "💡 Закрой Ableton Live или выгрузи плагин с дорожки, затем повтори попытку." -ForegroundColor Yellow
    }
} else {
    Write-Host "❌ Ошибка компиляции. Копирование отменено." -ForegroundColor Red
}