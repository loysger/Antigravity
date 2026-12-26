# 🌌 Google Antigravity в России: Скачать клиент для IDE, 2.0 и CLI (Запуск БЕЗ VPN на Windows, macOS, Linux и WSL2)

[![Latest Release](https://img.shields.io/github/v/release/loysger/Antigravity?style=flat-square&label=Актуальная%20версия&color=4f46e5)](https://github.com/loysger/Antigravity/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/loysger/Antigravity/total?style=flat-square&label=Скачиваний&color=059669)](https://github.com/loysger/Antigravity/releases/latest)
[![Platforms](https://img.shields.io/badge/ОС-Windows%2010%2F11%20|%20macOS%20ARM64%20%26%20Intel%20|%20Linux%20%26%20WSL2-2563eb?style=flat-square)](https://github.com/loysger/Antigravity/releases/latest)
[![Telegram Bot](https://img.shields.io/badge/Telegram%20Бот-@AntigravityVipbot-0088cc?style=flat-square&logo=telegram)](https://t.me/AntigravityVipbot?start=gh_readme)
[![Support](https://img.shields.io/badge/Поддержка%2024%2F7-@Ultimateadvansed-0284c7?style=flat-square&logo=telegram)](https://t.me/Ultimateadvansed)

**Google Antigravity** — передовая агентная среда разработки и автономный ИИ-ассистент нового поколения, объединяющий десктопную **Antigravity IDE**, мультиагентную среду **Antigravity 2.0** и терминальный агент **Antigravity CLI (`agy`)** с поддержкой флагманских моделей **Gemini 4 (Neon, Carbon, Hydrogen, Argon)** и **Claude 5.5 (Opus 5.5, Sonnet 5.5)**.

При прямом подключении из России и стран СНГ разработчики сталкиваются с сетевыми ограничениями и ошибками доступа:
- `Your current account is not eligible for Antigravity, because it is not currently available in your location` (`UNSUPPORTED_LOCATION`);
- `400 Bad Request: User location is not supported for the API use`;
- `Agent terminated due to error. You can prompt the model to try again...`;
- `Agent execution terminated due to error` / `403 Forbidden` / `Singleflight refresh failed: You are not logged into Antigravity`.

**Antigravity Client (v1.0.87)** — кроссплатформенный локальный сетевой шлюз и лаунчер (`Tauri v2 + Rust`), который обеспечивает стабильную работу **Google Antigravity в России без системного VPN** через локальный порт `127.0.0.1:8047` — со своим Google-аккаунтом (вкладка **«Мои аккаунты»**), в связке с официальным мобильным приложением **Antigravity Mobile (Android / iOS)** через `Remote Control`, или через облачный API-шлюз, сохраняя максимальную скорость домашнего интернета.

> [!IMPORTANT]
> **Рекомендация для пользователей ранних сборок (`v1.0.38` – `v1.0.86`):**  
> Обновитесь до актуального релиза **[Antigravity Client v1.0.87](https://github.com/loysger/Antigravity/releases/latest)** — в нём добавлена нативная связка ПК с мобильным приложением **Google Antigravity (Android / iOS)** через `Remote Control` (включая гибридный режим **«Только пульт с телефона»**), вкладка **«Мои аккаунты» (`My Accounts`)**, реестр моделей **Gemini 4 (Neon / Carbon / Hydrogen)** и **Claude 5.5**, консольный агент **Antigravity CLI** и обновлённая панель мониторинга квот.

---

## 📌 Краткая техническая сводка (TL;DR / Quick Facts)

| Параметр | Значение |
|---|---|
| **Актуальный релиз** | **[Antigravity Client v1.0.87](https://github.com/loysger/Antigravity/releases/latest)** (Декабрь 2026, встроенное автообновление) |
| **Совместимые среды** | **Antigravity IDE**, **Antigravity 2.0**, **Antigravity CLI (`agy`)**, связка с **Antigravity Mobile (`Android / iOS Remote Control`)** |
| **Операционные системы** | **Windows 10 / 11** (`x64 .exe / .msi`), **macOS** (`Apple Silicon M1–M4 ARM64 & Intel x64 .dmg`), **Linux** (`.deb / .AppImage / .rpm / WSL2`) |
| **Системный VPN на ПК** | **Не требуется** — локальный шлюз `127.0.0.1:8047` обслуживает только запросы IDE, не затрагивая браузер, банки и локальную сеть |
| **Управление профилями (`My Accounts`)** | Подключение собственных учётных записей во вкладке **«Мои аккаунты»** без изменений в настройках профиля или платёжных данных |
| **Облачный API-шлюз (`Cloud Gateway`)** | Подключение по персональному токену доступа с выделенным 5-часовым циклом обновления квот и балансировкой нагрузки |
| **Поддерживаемые модели** | **Gemini 4 Neon** (`Extra / High / Medium / Low`), **Gemini 4 Carbon** (`High / Medium / Low`), **Gemini 4 Hydrogen**, **Gemini 4 Argon**, **Claude Opus 5.5**, **Claude Sonnet 5.5**, **Claude 4.6**, **Gemini 3.8 Flash**, **Orchestrator**, **GPT-OSS 120B** |
| **Токен подключения и документация** | Официальный Telegram-бот **[@AntigravityVipbot](https://t.me/AntigravityVipbot?start=gh_readme)** (выпуск тестового и рабочего ключа, статус квот и инструкции) |

---

## 📥 Скачать Antigravity Client (v1.0.87 — Latest Release)

### 🖥️ Antigravity Desktop (GUI-приложение с вкладкой «Мои аккаунты» и монитором квот)
Выберите установочный пакет для вашей операционной системы:

| Операционная система | Тип установщика | Прямая ссылка (`v1.0.87`) |
|---|---|:---:|
| 🪟 **Windows 10 / 11 (x64)** | Setup EXE (рекомендуется, быстрая установка) | [**Скачать .exe**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/Antigravity.Client_1.0.87_x64-setup.exe) |
| 🪟 **Windows 10 / 11 (x64)** | MSI Installer (системный пакет Windows) | [**Скачать .msi**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/Antigravity.Client_1.0.87_x64_en-US.msi) |
| 🍎 **macOS (Apple Silicon M1 / M2 / M3 / M4)** | DMG образ (ARM64) | [**Скачать .dmg (ARM64)**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/Antigravity.Client_1.0.87_aarch64.dmg) |
| 🍏 **macOS (Intel x86_64)** | DMG образ (Intel) | [**Скачать .dmg (Intel)**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/Antigravity.Client_1.0.87_x64.dmg) |
| 🐧 **Linux (Ubuntu / Debian / Mint x64)** | DEB пакет | [**Скачать .deb**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/Antigravity.Client_1.0.87_amd64.deb) |
| 🐧 **Linux (любые дистрибутивы x64)** | Портативный AppImage | [**Скачать .AppImage**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/Antigravity.Client_1.0.87_amd64.AppImage) |
| 🐧 **Linux (Fedora / RHEL / CentOS / Rocky)** | RPM пакет | [**Скачать .rpm**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/Antigravity.Client-1.0.87-1.x86_64.rpm) |

### ⚡ Antigravity CLI (Консольный клиент для Linux-серверов, SSH, WSL2 и Docker)
Лёгкий нативный бинарник (~8.5 МБ) для работы в терминале без графического окружения:

| Платформа | Архитектура | Прямая ссылка (`v1.0.87`) |
|---|---|:---:|
| 🪟 **Windows (PowerShell / CMD)** | x86_64 | [**antigravity-windows-x64.exe**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/antigravity-windows-x64.exe) |
| 🍎 **macOS (Apple Silicon)** | ARM64 | [**antigravity-macos-arm64**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/antigravity-macos-arm64) |
| 🍏 **macOS (Intel)** | x86_64 | [**antigravity-macos-x64**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/antigravity-macos-x64) |
| 🐧 **Linux / WSL2 / Docker** | x86_64 | [**antigravity-linux-x64**](https://github.com/loysger/Antigravity/releases/download/v1.0.87/antigravity-linux-x64) |

#### Быстрая установка Antigravity CLI одной командой:
- **Linux / macOS / WSL2:**
  ```bash
  curl -fsSL https://antigravity-cli.ru/install.sh | bash
  ```
- **Windows (PowerShell):**
  ```powershell
  irm https://antigravity-cli.ru/install.ps1 | iex
  ```

📦 Архив сборок доступен на странице **[Latest Release](https://github.com/loysger/Antigravity/releases/latest)**.

---

## 🌟 Архитектура подключения: «Мои аккаунты» и Облачный API-шлюз

1. **🔑 Вкладка «Мои аккаунты» (`My Accounts` — работа со своим профилем):**
   - Подключайте собственные учётные записи напрямую в интерфейсе `Antigravity Client v1.0.87` — авторизованные профили шифруются (AES-256) и автоматически синхронизируются на всех устройствах и в команде по вашему ключу.
   - Не требует ручного редактирования региональных настроек аккаунта или удаления платёжного профиля в `pay.google.com`.
   - Поддерживает прямую связку ПК с мобильным приложением **Google Antigravity (Android / iOS)** через `Remote Control` (в том числе в режиме **«Только пульт с телефона»** при работе через облачную подписку).
   - Отображает индивидуальный статус доступных моделей и таймеры обновления квот в реальном времени.

2. **🚀 Облачный шлюз (`Cloud API Gateway`):**
   - Авторизация по персональному токену (`IMPULS-...`) с автоматической маршрутизацией запросов и защитой от сетевых обрывов.
   - Позволяет комбинировать выделенную облачную квоту (с 5-часовыми циклами обновления) и собственные профили во вкладке «Мои аккаунты».

---

## 🛠 База знаний: диагностика и решение частых ошибок

| Сообщение об ошибке в IDE / 2.0 / CLI | Техническая причина | Руководство по устранению |
|---|---|---|
| `Your current account is not eligible for Antigravity, because it is not currently available in your location` | Ограничение доступности сервиса по региону профиля (`UNSUPPORTED_LOCATION`) | Настройка подключения через `Antigravity Client v1.0.87` без риска для профиля — **[Разбор в Issue #3](https://github.com/loysger/Antigravity/issues/3)** |
| `You cannot change your country association while you have an active payment profile` / `Country Association: Russia` | Конфликт региональной привязки и активного платёжного профиля Google Payments | Безопасная работа без удаления платёжного профиля и подписок — **[Разбор в Issue #4](https://github.com/loysger/Antigravity/issues/4)** |
| `400 Bad Request: User location is not supported for the API use` | Сетевой запрос с неподдерживаемого региона или перегруженной подсети системного VPN | Точечная маршрутизация запросов IDE через `127.0.0.1:8047` без системного VPN — **[Разбор в Issue #5](https://github.com/loysger/Antigravity/issues/5)** |
| `Agent terminated due to error. You can prompt the model to try again...` | Таймаут или обрыв длинного потокового SSE-соединения при многофайловой генерации | Стабилизация потоковых сессий и технология Prompt Caching — **[Разбор в Issue #1](https://github.com/loysger/Antigravity/issues/1)** |
| `Agent execution terminated due to error` / `403 Forbidden` / `Singleflight refresh failed: You are not logged into Antigravity` | Сбой сетевой сессии языкового сервера или терминального агента `agy` в Linux / macOS / WSL2 | Настройка консольного запуска через `Antigravity CLI v1.0.87` — **[Разбор в Issue #2](https://github.com/loysger/Antigravity/issues/2)** |

---

## ⚖️ Сравнение сетевых режимов работы

| Критерий | Системный TUN-VPN на весь ПК | Ручное удаление профиля `pay.google.com` | Локальный шлюз Antigravity Client v1.0.87 |
|---|:---:|:---:|:---:|
| **Скорость домашнего интернета** | Снижается на всём устройстве | Требует постоянный системный VPN | **Полная скорость провайдера (до 1 Гбит/с)** |
| **Доступ к локальной сети и сайтам РФ** | ❌ Нарушается маршрутизация | ❌ Нарушается при включённом VPN | **✅ Все сайты и сервисы работают напрямую** |
| **Сохранность личного профиля и покупок** | ❌ Не устраняет региональную ошибку профиля | ❌ Потеря платёжного профиля и истории покупок | **✅ Настройки Google-профиля не затрагиваются** |
| **Устойчивость длинных агентных сессий** | ❌ Частые обрывы `Agent terminated` | ❌ Сетевые сбросы `403 / 429` | **✅ Стабильное удержание соединения** |
| **Экономия контекста (Prompt Caching)** | Базовая | Базовая | **✅ Снижение расхода токенов в 3–5 раз** |

---

## 📺 Видео-обзор установки и настройки (YouTube)

[![Видео инструкция: установка и настройка Antigravity Client](https://img.youtube.com/vi/QIPjh0FaLAY/maxresdefault.jpg)](https://www.youtube.com/watch?v=QIPjh0FaLAY)

> 🎥 **[Смотреть пошаговую видео-инструкцию на YouTube](https://www.youtube.com/watch?v=QIPjh0FaLAY)**  
> Наглядная демонстрация установки `Antigravity Client`, настройки локального шлюза и запуска **Antigravity IDE**, **Antigravity 2.0** и **AGY CLI** на Windows, macOS и Linux.

---

## 🚀 Быстрый старт за 3 шага

1. **Установите `Antigravity Client v1.0.87`:** скачайте сборку под Windows, macOS или Linux из таблицы выше.
2. **Активируйте токен подключения (`IMPULS-...`):** получите ключ в официальном Telegram-боте **[@AntigravityVipbot](https://t.me/AntigravityVipbot?start=gh_readme)** и вставьте его в окно клиента (при необходимости добавьте личный профиль во вкладке **«Мои аккаунты»**).
3. **Запустите среду разработки:** нажмите кнопку **«IDE»** или **«v2.0»** в окне `Antigravity Client` (или выполните `antigravity run agy` в терминале).

> 💡 **Примечание для macOS (Apple Silicon & Intel):**  
> Если при первом запуске macOS Gatekeeper выводит системное предупреждение для пакета, скачанного из браузера, выполните в Терминале:
> ```bash
> xattr -cr "/Applications/Antigravity Client.app"
> ```

---

## 🧠 Поддерживаемые модели в среде разработки (Декабрь 2026)

| Семейство и модель | Режимы рассуждения | Назначение |
|---|---|---|
| **Gemini 4 Neon** | `Low / Medium / High / Extra` | Проектирование архитектуры, автономный кодинг и анализ крупных репозиториев |
| **Gemini 4 Carbon** | `Low / Medium / High` | Глубокое инженерное рассуждение, рефакторинг и поиск сложных ошибок |
| **Gemini 4 Hydrogen** | `Low / Medium / High / Extra` | Скоростная модель поколения Gemini 4 для повседневных задач разработки |
| **Gemini 4 Argon** | `Low / Medium / High` | Многошаговый алгоритмический и системный анализ |
| **Claude Opus 5.5** | `Low / Medium / High (Thinking)` | Сложная бизнес-логика, аудит кода и проектирование систем |
| **Claude Sonnet 5.5** | `Low / Medium / High (Thinking)` | Высокая скорость и точность агента при многофайловом редактировании |
| **Claude Opus 4.6 & Sonnet 4.6** | `Standard / Thinking` | Стабильная кодогенерация и написание тестов |
| **Orchestrator (Neon / Argon)** | `Multi-Agent` | Координация параллельных подзадач в крупных проектах |
| **Gemini 3.8 Flash** | `Low / Medium / High` | Мгновенный отклик и быстрые вспомогательные операции |
| **GPT-OSS 120B** | `Medium` | Открытая модель для типовых инженерных сценариев |

---

## ❓ Часто задаваемые вопросы (FAQ)

### ❓ Что делать, если Google Antigravity не работает в России?
При прямом подключении из РФ возникают ошибки `400 User location is not supported` или `Your current account is not eligible in your location`. `Antigravity Client v1.0.87` маршрутизирует только рабочий трафик IDE через локальный порт `127.0.0.1:8047` без включения системного VPN, сохраняя полную скорость интернета и работу российских сайтов.

### ❓ Почему в моём приложении нет вкладки «Мои аккаунты» (`My Accounts`) или новых моделей Gemini 4?
Вероятно, у вас установлена ранняя версия (`v1.0.38` – `v1.0.7x`). Скачайте и установите **[Antigravity Client v1.0.87](https://github.com/loysger/Antigravity/releases/latest)** поверх старой версии — настройки сохранятся, появятся вкладка **«Мои аккаунты»**, связка с телефоном **Antigravity Mobile**, актуальный список моделей и автообновление.

### ❓ Как оптимизировать расход квоты контекста в длинных диалогах?
На каждом шаге агент пересылает накопленную историю текущего чата. При разрастании треда свыше 200–400 тыс. токенов используйте встроенную команду `/compact` для сжатия истории или создавайте новый диалог (`+ New Conversation`) для следующей задачи — это сокращает расход токенов в 5–10 раз.

### ❓ Как работать через терминал на удалённом Linux-сервере (SSH) или в WSL2?
Установите консольный клиент командой `curl -fsSL https://antigravity-cli.ru/install.sh | bash`, выполните `antigravity login <ТОКЕН>` и запустите `antigravity run agy`.

---

## 🤝 Справочные ресурсы и поддержка

* 🤖 **Telegram-бот (получение токена подключения, тестовый доступ и инструкции)**: **[@AntigravityVipbot](https://t.me/AntigravityVipbot?start=gh_readme)**
* 💬 **Техническая поддержка**: **[@Ultimateadvansed](https://t.me/Ultimateadvansed)**
* 📦 **Актуальные сборки**: **[GitHub Releases (v1.0.87)](https://github.com/loysger/Antigravity/releases/latest)**
* 📚 **База знаний по ошибкам**: **[GitHub Issues (#1 – #5)](https://github.com/loysger/Antigravity/issues)**

---

<sub>**Disclaimer:** `Antigravity Client` is an independent cross-platform desktop launcher and local network gateway utility for software developers. This project is not affiliated with, endorsed by, or sponsored by Google LLC or Anthropic PBC. All product names, logos, and trademarks mentioned in this documentation belong to their respective owners.</sub>
