<div align="center">

# LauncherZapretByVoron

Современный GUI-оболочка для DPI-обхода **zapret** (Discord / YouTube и др.) для Windows.

A modern, frameless dark-mode GUI wrapper for the **zapret** DPI-bypass engine on Windows.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-blue.svg)](https://github.com/WRavenR/launcher-zapret-by-voron)
[![Engine](https://img.shields.io/badge/engine-zapret-green.svg)](https://github.com/Flowseal/zapret-discord-youtube)
[![Support on Boosty](https://img.shields.io/badge/Boosty-support-ff5c9e.svg)](https://boosty.to/blackravenofficial/posts/d46502f7-6963-4bd1-8322-dd30acdf9d79?share=post_link)

**[⬇ Скачать установщик (Releases)](#-скачивание--download)** · [Сборка из исходников](#-сборка-из-исходников--build-from-source) · [Лицензии](#-лицензии--license) · [💜 Поддержать](#-поддержать--support)

</div>

---

## О программе / About

LauncherZapretByVoron — это порт инструмента `zapret-discord-youtube` в удобное
десктоп-приложение с тёмным безрамочным интерфейсом, русским и английским языком,
простым и экспертным режимами, переключением стратегий «на лету» и проверкой
соединения. Ядро обхода остаётся оригинальным zapret (MIT), приложение лишь
управляет им.

LauncherZapretByVoron wraps the open-source **zapret** DPI-bypass engine in a modern
frameless dark UI with RU/EN languages, simple & expert modes, on-the-fly strategy
switching and connection checks. The bypass core remains the original zapret (MIT);
this app only orchestrates it.

### Возможности / Features
- Простой и экспертный режимы / Simple & expert modes
- Переключение стратегий без перезапуска / Strategy switching on the fly
- Проверка соединения с подсказкой / Connection check with suggestions
- RU / EN интерфейс, тёмная тема, плавные анимации
- Тихая установка, детект уже установленной копии, защита от блокировки файлов драйвера
- Работает как обычная программа (установка в `%LocalAppData%`, без прав на систему)

## ⬇ Скачивание / Download

Готовый установщик публикуется **только в разделе [Releases](https://github.com/WRavenR/launcher-zapret-by-voron/releases)**
(отдельный раздел GitHub), а не в исходном коде.

The installer is published **only under [Releases](https://github.com/WRavenR/launcher-zapret-by-voron/releases)**, not in the source tree.

1. Откройте страницу **Releases** этого репозитория.
2. Скачайте `LauncherZapretByVoron-<версия>-setup.exe`.
3. Запустите (потребуются права администратора для управления драйвером обхода).

## 🛠 Сборка из исходников / Build from source

Требования / Requirements:
- **Rust** (stable, x86_64) + **Cargo**
- **.NET Framework 4.x** (только для сборки установщика, есть в любой Windows 10/11)

```powershell
# 1. Клонировать
git clone https://github.com/WRavenR/launcher-zapret-by-voron.git && cd launcher-zapret-by-voron

# 2. Собрать приложение + portable zip + установщик
.\build\build.ps1 -Installer
```

Артефакты появятся в `dist\` (portable zip) и `installer\` (setup exe).
Зависимости Rust подтягиваются с crates.io (vendored-копия не нужна).

## 🔐 Приватность / Privacy

- Приложение не собирает телеметрию и не отправляет данные.
- В репозитории нет ключей, паролей, логов или персональных списков.
- Пользовательские списки (`*-user.txt`) создаются локально и не публикуются.

## 📄 Лицензии / License

- Код приложения — **MIT** (см. [LICENSE](LICENSE)).
- Сторонние компоненты (zapret — MIT, WinDivert — LGPLv3/GPLv2, Cygwin — GPL)
  остаются под своими лицензиями; см. [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
- Бинарники WinDivert поставляются **неизменёнными**; исходники:
  https://github.com/basil00/WinDivert
- Проект **не аффилирован** и не одобряется авторами оригинала (bol-van, Flowseal,
  basil00); имена используются только для атрибуции. / Not affiliated with upstream authors.

## 💜 Поддержать / Support

Программа полностью **бесплатная** и с открытым исходным кодом — скачать её можно
всегда и без оплаты. Если проект оказался полезным, ты можешь поддержать автора
на **Boosty** (разовая сумма или подписка — по желанию):

**[🔗 Поддержать на Boosty](https://boosty.to/blackravenofficial/posts/d46502f7-6963-4bd1-8322-dd30acdf9d79?share=post_link)**

Донат идёт на развитие: новые стратегии, обновления и тест-устройства.
Поддержка **не влияет** на доступ к файлу — ссылка на Releases открыта всем.

## ⚠ Дисклеймер / Disclaimer

Программа предназначена для обхода ограничений DPI на устройствах, где это
разрешено законом. Используйте ответственно и в соответствии с законодательством
вашей страны. Авторы несут ответственность только за код, Provided "AS IS".