# 🌌 Google Antigravity в России и СНГ: Скачать клиент для Antigravity IDE, 2.0 и CLI `agy` — запуск БЕЗ VPN со своим аккаунтом или готовым Pro-пулом (Windows, macOS, Linux, WSL2)

[![Latest Release](https://img.shields.io/github/v/release/loysger/Antigravity?style=flat-square&label=Актуальная%20версия&color=4f46e5)](https://github.com/loysger/Antigravity/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/loysger/Antigravity/total?style=flat-square&label=Скачиваний&color=059669)](https://github.com/loysger/Antigravity/releases/latest)
[![Platforms](https://img.shields.io/badge/ОС-Windows%2010%2F11%20|%20macOS%20ARM64%20%26%20Intel%20|%20Linux%20%26%20WSL2-2563eb?style=flat-square)](https://github.com/loysger/Antigravity/releases/latest)
[![Telegram Bot](https://img.shields.io/badge/Telegram%20Бот-@AntigravityVipbot-0088cc?style=flat-square&logo=telegram)](https://t.me/AntigravityVipbot?start=gh_readme)
[![Support](https://img.shields.io/badge/Поддержка%2024%2F7-@Ultimateadvansed-0284c7?style=flat-square&logo=telegram)](https://t.me/Ultimateadvansed)

**Google Antigravity** — флагманская агентная среда разработки нового поколения от Google, объединяющая десктопную **Antigravity IDE**, мультиагентную среду **Antigravity 2.0** и терминальный агент **Antigravity CLI (`agy`)** с доступом к моделям **Gemini 4 (Neon, Carbon, Hydrogen, Argon)** и **Claude 5.5 (Opus 5.5, Sonnet 5.5)**.

Из России, Беларуси и ряда стран СНГ прямой вход и работа в Google Antigravity блокируются по IP и постоянному региону Google-профиля (`Country Association: Russia`), вызывая ошибки:
- `Your current account is not eligible for Antigravity, because it is not currently available in your location` (`UNSUPPORTED_LOCATION`);
- `400 Bad Request: User location is not supported for the API use`;
- `Agent terminated due to error. You can prompt the model to try again...`;
- `Agent execution terminated due to error` / `403 Forbidden` / `Singleflight refresh failed: You are not logged into Antigravity`.

**Antigravity Client (v1.0.84)** — нативный кроссплатформенный десктопный и консольный шлюз (`Tauri v2 + Rust`), который запускает **Antigravity IDE**, **Antigravity 2.0** и **CLI `agy`** **без системного VPN на компьютере**, на полной скорости домашнего интернета — **как со своим личным Google-аккаунтом (`@gmail.com`), так и через готовые серверные пулы Google AI Pro (`Х1 / Х3 / Х5`)**.

> [!IMPORTANT]
> **Обновление для пользователей старых версий (`v1.0.38` – `v1.0.83`):**  
> В актуальном релизе **[Antigravity Client v1.0.84](https://github.com/loysger/Antigravity/releases/latest)** добавлены вкладка **«Мои аккаунты» (`My Accounts`)** для подключения собственных `@gmail.com` без смены страны профиля, полная линейка моделей **Gemini 4 (Neon / Carbon / Hydrogen)** и **Claude 5.5**, нативный терминальный агент **Antigravity CLI** и точный мониторинг 5-часовых и недельных квот. Если у вас установлена версия `v1.0.38` или старше — скачайте `v1.0.84` ниже.

---

## 📌 Краткая техническая сводка (TL;DR / Quick Facts)

| Параметр | Значение |
|---|---|
| **Актуальный релиз** | **[Antigravity Client v1.0.84](https://github.com/loysger/Antigravity/releases/latest)** (Декабрь 2026, встроенное автообновление) |
| **Поддерживаемые продукты** | **Google Antigravity IDE**, **Antigravity 2.0**, **Antigravity CLI (`agy`)** (SSH, WSL2, Docker, Headless) |
| **Операционные системы** | **Windows 10 / 11** (`x64 .exe / .msi`), **macOS** (`Apple Silicon M1–M4 ARM64 & Intel x64 .dmg`), **Linux** (`.deb / .AppImage / .rpm / WSL2`) |
| **Системный VPN на ПК** | **Не требуется** — работает точечный локальный мост `127.0.0.1:8047` только для IDE (банки РФ, Госуслуги, игры и браузер работают напрямую) |
| **Режим №1 — «Мои аккаунты» (BYOA)** | Подключение своих личных `@gmail.com` (бесплатных Free или с собственной подпиской Google AI Pro / Ultra) без смены региона Google и без удаления платежного профиля |
| **Режим №2 — Серверный Google AI Pro** | Готовые пулы **Х1 / Х3 / Х5** с 5-часовыми циклами квот — зарубежная карта и личный Google-аккаунт вообще не нужны |
| **Доступные ИИ-модели** | **Gemini 4 Neon** (`Extra / High / Medium / Low`), **Gemini 4 Carbon** (`High / Medium / Low`), **Gemini 4 Hydrogen**, **Gemini 4 Argon**, **Claude Opus 5.5**, **Claude Sonnet 5.5**, **Claude 4.6**, **Gemini 3.8 Flash**, **Orchestrator**, **GPT-OSS 120B** |
| **Получение ключа и тест** | Автоматическая выдача в Telegram-боте **[@AntigravityVipbot](https://t.me/AntigravityVipbot?start=gh_readme)** (доступен пробный тест, тариф «Свой аккаунт» и серверные пулы Pro) |

---

## 📥 Скачать Antigravity Client (v1.0.84 — Latest Release)

### 🖥️ Antigravity Desktop (GUI-приложение с вкладкой «Мои аккаунты» и дашбордом квот)
Выберите официальный установщик для вашей операционной системы:

| Операционная система | Тип установщика | Прямая ссылка (`v1.0.84`) |
|---|---|:---:|
| 🪟 **Windows 10 / 11 (x64)** | Setup EXE (рекомендуется, быстрая установка) | [**Скачать .exe**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/Antigravity.Client_1.0.84_x64-setup.exe) |
| 🪟 **Windows 10 / 11 (x64)** | MSI Installer (системный пакет Windows) | [**Скачать .msi**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/Antigravity.Client_1.0.84_x64_en-US.msi) |
| 🍎 **macOS (Apple Silicon M1 / M2 / M3 / M4)** | DMG образ (ARM64) | [**Скачать .dmg (ARM64)**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/Antigravity.Client_1.0.84_aarch64.dmg) |
| 🍏 **macOS (Intel x86_64)** | DMG образ (Intel) | [**Скачать .dmg (Intel)**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/Antigravity.Client_1.0.84_x64.dmg) |
| 🐧 **Linux (Ubuntu / Debian / Mint x64)** | DEB пакет | [**Скачать .deb**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/Antigravity.Client_1.0.84_amd64.deb) |
| 🐧 **Linux (любые дистрибутивы x64)** | Портативный AppImage | [**Скачать .AppImage**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/Antigravity.Client_1.0.84_amd64.AppImage) |
| 🐧 **Linux (Fedora / RHEL / CentOS / Rocky)** | RPM пакет | [**Скачать .rpm**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/Antigravity.Client-1.0.84-1.x86_64.rpm) |

### ⚡ Antigravity CLI (Терминальный агент для Linux-серверов, SSH, WSL2 и Docker)
Сверхлёгкий нативный бинарник (~8.5 МБ) для консольной работы и запуска `agy` без графического окружения:

| Платформа | Архитектура | Прямая ссылка (`v1.0.84`) |
|---|---|:---:|
| 🪟 **Windows (PowerShell / CMD)** | x86_64 | [**antigravity-windows-x64.exe**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/antigravity-windows-x64.exe) |
| 🍎 **macOS (Apple Silicon)** | ARM64 | [**antigravity-macos-arm64**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/antigravity-macos-arm64) |
| 🍏 **macOS (Intel)** | x86_64 | [**antigravity-macos-x64**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/antigravity-macos-x64) |
| 🐧 **Linux / WSL2 / Docker** | x86_64 | [**antigravity-linux-x64**](https://github.com/loysger/Antigravity/releases/download/v1.0.84/antigravity-linux-x64) |

#### Быстрая установка Antigravity CLI одной командой в терминале:
- **Linux / macOS / WSL2:**
  ```bash
  curl -fsSL https://antigravity-cli.ru/install.sh | bash
  ```
- **Windows (PowerShell):**
  ```powershell
  irm https://antigravity-cli.ru/install.ps1 | iex
  ```

📦 Все актуальные дистрибутивы всегда доступны по постоянному адресу **[Latest Release](https://github.com/loysger/Antigravity/releases/latest)**.

---

## 🌟 Два режима работы: Свой Google-аккаунт (BYOA) или Серверный Pro

1. **🔑 Режим «Мои аккаунты» (BYOA — работа со своим `@gmail.com`):**
   - Подключайте свои личные российские или зарубежные аккаунты Google прямо во вкладке **«Мои аккаунты» (`My Accounts`)** внутри `Antigravity Client v1.0.84`.
   - **Не нужно** менять страну в `Google Country Association Form`, **не нужно** удалять карты и платёжный профиль в `pay.google.com` и не нужно рисковать блокировкой основного аккаунта.
   - На бесплатном личном Google-профиле сразу открывается **Gemini 4 Hydrogen** (недельный цикл Google), а если на вашем аккаунте оформлена подписка **Google AI Pro / Ultra** — работают все старшие модели и 5-часовые квоты на максимальной скорости без VPN.

2. **🚀 Режим «Серверный Google AI Pro» (готовые пулы `Х1 / Х3 / Х5`):**
   - Личный аккаунт Google и зарубежная банковская карта **вообще не требуются**.
   - Вы получаете готовый гарантированный объём квот уровня **1×, 3× или 5× Google AI Pro** с автоматическим обновлением каждые **5 часов**, доступом к **Gemini 4 Neon / Carbon / Hydrogen** и **Claude Opus 5.5 / Sonnet 5.5**, плюс бонусные слоты во вкладке «Мои аккаунты» для гибридной работы.

---

## 🛠 Таблица диагностики и решения ошибок Google Antigravity

| Текст ошибки в IDE / Antigravity 2.0 / CLI | Причина возникновения | Готовое решение и подробный разбор |
|---|---|---|
| `Your current account is not eligible for Antigravity, because it is not currently available in your location` | Блокировка по региону Google-профиля (`UNSUPPORTED_LOCATION` для РФ/СНГ даже при включённом VPN) | Вход через `Antigravity Client v1.0.84` (вкладка «Мои аккаунты» или серверный пул) без смены страны — **[Инструкция в Issue #3](https://github.com/loysger/Antigravity/issues/3)** |
| `You cannot change your country association while you have an active payment profile` / `Country associated with your account: Russia` | Отказ формы `Google Country Association` из-за рублёвого профиля `pay.google.com` или истории входов из РФ | Работа под своим РФ-аккаунтом без удаления платёжного профиля и подписок — **[Инструкция в Issue #4](https://github.com/loysger/Antigravity/issues/4)** |
| `400 Bad Request: User location is not supported for the API use` | Прямой запрос с российского IP или заблокированной подсети публичного датацентрового VPN | Точечная маршрутизация только трафика IDE через `127.0.0.1:8047` без системного VPN — **[Инструкция в Issue #5](https://github.com/loysger/Antigravity/issues/5)** |
| `Agent terminated due to error. You can prompt the model to try again...` | Разрыв длинного потокового ответа (SSE) при генерации кода или `HTTP 429` на перегруженном VPN | Непрерывное удержание сессии, Prompt Caching и чистый резидентный маршрут — **[Инструкция в Issue #1](https://github.com/loysger/Antigravity/issues/1)** |
| `Agent execution terminated due to error` / `403 Forbidden` / `Singleflight refresh failed: You are not logged into Antigravity` | Сбой авторизации фонового языкового сервера и консольного агента `agy` в Linux, macOS и WSL2 | Запуск через `Antigravity CLI v1.0.84` (`antigravity run agy`) или локальный мост — **[Инструкция в Issue #2](https://github.com/loysger/Antigravity/issues/2)** |

---

## ⚖️ Сравнение способов запуска Google Antigravity в РФ

| Критерий | Обычный системный VPN | Ручная смена страны Google (удаление `pay.google.com`) | Antigravity Client v1.0.84 |
|---|:---:|:---:|:---:|
| **Скорость домашнего интернета** | Падает до 10–30 Мбит/с на всём ПК | Требует постоянный TUN-VPN | **100% скорость провайдера (до 1 Гбит/с)** |
| **Банки РФ, Госуслуги, локальная сеть** | ❌ Ломаются / требуют выключения VPN | ❌ Ломаются при включённом VPN | **✅ Работают напрямую без ограничений** |
| **Сохранность личного Google-профиля** | ❌ Не решает `not eligible in your location` | ❌ Потеря платёжного профиля и отказ в 70%+ случаев | **✅ Вход со своим `@gmail.com` без правок профиля** |
| **Стабильность длинных агентных задач** | ❌ Обрывы `Agent terminated due to error` | ❌ Частые `403 / 429` на VPN-нодах | **✅ Стабильный стрим без сброса контекста** |
| **Доступ без зарубежной карты оплаты** | ❌ Нет (нужна иностранная карта для Pro) | ❌ Нет | **✅ Готовые тарифы Pro Х1 / Х3 / Х5 (СБП, карты РФ, USDT)** |
| **Экономия квоты (Prompt Caching)** | Базовая | Базовая | **✅ Снижение расхода токенов в 3–5 раз** |

---

## 📺 Видео-инструкция по установке и запуску БЕЗ VPN (YouTube)

[![Видео инструкция: запуск и настройка Google Antigravity в России без VPN](https://img.youtube.com/vi/QIPjh0FaLAY/maxresdefault.jpg)](https://www.youtube.com/watch?v=QIPjh0FaLAY)

> 🎥 **[Смотреть пошаговую видео-инструкцию на YouTube](https://www.youtube.com/watch?v=QIPjh0FaLAY)**  
> Полный разбор за 3 минуты: установка `Antigravity Client`, активация ключа из **[@AntigravityVipbot](https://t.me/AntigravityVipbot?start=gh_readme)**, подключение личного аккаунта или серверного пула и одновременный запуск **Antigravity IDE**, **Antigravity 2.0** и **AGY CLI**.

---

## 🚀 Быстрый старт за 3 шага

1. **Установите актуальный клиент (`v1.0.84`):** скачайте пакет под Windows, macOS или Linux из таблицы выше.
2. **Получите ключ доступа (`IMPULS-...`):** откройте официальный Telegram-бот **[@AntigravityVipbot](https://t.me/AntigravityVipbot?start=gh_readme)** (доступен пробный тест, тариф «Свой аккаунт» от 290 ₽ и серверные подписки Google AI Pro `Х1 / Х3 / Х5`).
3. **Запустите среду из окна клиента:**
   - Вставьте ключ в `Antigravity Client` (при работе со своим `@gmail.com` добавьте его во вкладке **«Мои аккаунты»**).
   - Нажмите кнопку запуска **«IDE»** или **«v2.0»** прямо из окна `Antigravity Client` — среда откроется сразу с активным доступом и актуальными квотами моделей (нажимать вручную `Continue with Google` на стартовом экране самой IDE не нужно).

> 💡 **Для пользователей macOS (Apple Silicon & Intel):**  
> Если при первом открытии macOS Gatekeeper показывает предупреждение о неподписанном пакете, выполните одну команду в Терминале:
> ```bash
> xattr -cr "/Applications/Antigravity Client.app"
> ```

---

## 🧠 Актуальный реестр поддерживаемых ИИ-моделей (Декабрь 2026)

| Семейство и модель | Уровни мышления | Оптимальное назначение |
|---|---|---|
| **Gemini 4 Neon** | `Low / Medium / High / Extra` | Новейшая флагманская линейка Google для сложной архитектуры, агентного кодинга и больших репозиториев |
| **Gemini 4 Carbon** | `Low / Medium / High` | Прецизионное инженерное рассуждение, рефакторинг сложных систем и поиск скрытых багов |
| **Gemini 4 Hydrogen** | `Low / Medium / High / Extra` | Универсальная скоростная модель Gemini 4 для ежедневной разработки (доступна в т.ч. на Free BYOA) |
| **Gemini 4 Argon** | `Low / Medium / High` | Глубокий многошаговый анализ и проектирование алгоритмов |
| **Claude Opus 5.5** | `Low / Medium / High (Thinking)` | Флагман Anthropic для сверхсложной бизнес-логики, аудита безопасности и проектирования с нуля |
| **Claude Sonnet 5.5** | `Low / Medium / High (Thinking)` | Эталонный баланс скорости и точности автономного агента при многофайловых правках |
| **Claude Opus 4.6 & Sonnet 4.6** | `Standard / Thinking` | Проверенные модели поколения Claude 4.6 для стабильной генерации и тестов |
| **Orchestrator (Neon / Argon)** | `Multi-Agent Swarm` | Координатор роя параллельных субагентов для масштабных задач по всему проекту |
| **Gemini 3.8 Flash** | `Low / Medium / High` | Мгновенный отклик, быстрые точечные правки и вспомогательные агентные операции |
| **GPT-OSS 120B** | `Medium` | Открытая модель на 120 млрд параметров для типовых инженерных задач |

*(Поддержка **Prompt Caching** сохраняет контекст кодовой базы между шагами агента, ускоряя отклик на 40–60% и снижая расход 5-часовой и недельной квоты в 3–5 раз.)*

---

## ❓ Часто задаваемые вопросы (FAQ)

### ❓ Почему в моём клиенте нет вкладки «Мои аккаунты» (`My Accounts`) или новых моделей Gemini 4 Neon / Carbon?
Скорее всего, у вас установлена ранняя сборка (`v1.0.38` – `v1.0.7x`), скачанная по старой ссылке. Установите актуальную версию **[Antigravity Client v1.0.84](https://github.com/loysger/Antigravity/releases/latest)** поверх старой — ваш ключ сохранится, появятся вкладка **«Мои аккаунты»**, точные карточки квот всех 20+ моделей и встроенное автообновление.

### ❓ Можно ли одновременно работать со своим Google-аккаунтом и серверным пулом Pro?
Да. На серверных тарифах `Х1 / Х3 / Х5` вам выделяется готовый серверный пул Google AI Pro **плюс** дополнительные слоты во вкладке **«Мои аккаунты»** — клиент умеет бесшовно комбинировать оба источника квот.

### ❓ Как экономить квоту Google AI Pro в длинных диалогах Antigravity?
В агентном режиме IDE на каждом шаге пересылает историю текущего чата. Когда диалог разрастается свыше 200–400 тыс. токенов, используйте команду `/compact` прямо в чате для умного сжатия контекста или открывайте `+ New Conversation` под каждую новую задачу — это увеличивает ресурс 5-часовой и недельной квоты в 5–10 раз.

### ❓ Работает ли Antigravity CLI на удалённом Linux VPS по SSH и внутри WSL2?
Да. Установите нативный консольный бинарник командой `curl -fsSL https://antigravity-cli.ru/install.sh | bash`, выполните `antigravity login <ВАШ_КЛЮЧ>` и запускайте `antigravity run agy` — графическая оболочка не требуется.

---

## 🤝 Подключение, тарифы и техническая поддержка

* 🤖 **Официальный Telegram-бот (ключ доступа, тест, «Свой аккаунт» и серверные пулы Pro Х1 / Х3 / Х5)**: **[@AntigravityVipbot](https://t.me/AntigravityVipbot?start=gh_readme)**
* 💬 **Живая техподдержка в Telegram**: **[@Ultimateadvansed](https://t.me/Ultimateadvansed)**
* 📦 **Страница актуальных сборок**: **[GitHub Releases (Latest — v1.0.84)](https://github.com/loysger/Antigravity/releases/latest)**
* 📚 **База знаний по ошибкам**: **[GitHub Issues (#1 – #5)](https://github.com/loysger/Antigravity/issues)**
