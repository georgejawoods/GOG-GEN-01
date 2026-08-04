# [ GOGIK // AUDIO ]

## GOG // GEN-01

> **PLG-05 // UTILITY**  
> *Техно-минимализм для саунд-дизайна. Разработано на чистом Rust.*

![Rust](https://img.shields.io/badge/Made%20with-Rust-black?style=for-the-badge&logo=rust)
![VST3](https://img.shields.io/badge/Format-VST3-blue?style=for-the-badge)
![CLAP](https://img.shields.io/badge/Format-CLAP-red?style=for-the-badge)
![Standalone](https://img.shields.io/badge/Format-Standalone-darkgray?style=for-the-badge)

Лабораторный генератор тестовых сигналов для калибровки цепей и измерений. Часть экосистемы **GOGIK AUDIO**. Плагин предлагает математически чистую генерацию волн без алиасинга, строгую нормализацию внутренней архитектуры и интерактивное управление в фирменном "Bento" дизайне.

---

### ⚙️ ТЕХНИЧЕСКИЕ ОСОБЕННОСТИ

* **DSP Ядро:** Математически чистая генерация сигналов (Sine, White Noise, Impulse) без алиасинга для калибровки аудиоцепей.
* **UI & Визуализация:** Потокобезопасные элементы управления и мониторинга выходного сигнала. Отрисовка интерфейса базируется на фреймворке `egui` (через `nih_plug_egui`) с использованием общей библиотеки стилей `gog_common`.
* **Сглаживание (Smoothing):** Линейное сглаживание параметров (`SmoothingStyle::Linear`) с окном 50ms для исключения щелчков при переключении типов волн и частот.

---

### 📦 ФОРМАТЫ И СОВМЕСТИМОСТЬ

Плагин поставляется в следующих форматах (64-bit):

* **VST3** (Windows / macOS)
* **CLAP** (Windows / macOS)
* **Standalone** (Desktop Executable с поддержкой флага `--period-size 2048`)

---

### 🛠 СБОРКА ИЗ ИСХОДНОГО КОДА

Проект использует фреймворк [nih_plug](https://github.com/robbert-vdh/nih-plug) и встроенную утилиту `xtask` для оркестровки сборки бандлов.

**1. Предварительные требования:**

* Установленный `rustup` (актуальная стабильная версия Rust).

**2. Клонирование и сборка:**

```bash
git clone [https://github.com/georgejawoods/GOG-GEN-01.git](https://github.com/georgejawoods/GOG-GEN-01.git)
cd GOG-GEN-01

# Сборка Release-версии (автоматически соберет VST3, CLAP и Standalone)
cargo xtask bundle gen-01 --release
```

Собранные бандлы будут находиться в директории target/bundled/gen-01.vst3.

📜 ЛИЦЕНЗИЯ
Open Source / Внутренняя разработка.

© 2026 GOGIK AUDIO. Все права защищены.
