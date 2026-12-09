# OneGlass Web

Сайт с тем же функционалом, что и настольная программа OneGlass (корень этого репозитория, `..`).
Пользователь загружает три снимка пробы (УФ, зелёный, красный). Сайт находит объекты,
рисует рамки, строит сводку и описание. Порог уверенности задаётся ползунком (5–95 %).

- **frontend/** — Next.js 16 (React 19, TypeScript). Страницы:
  - `/` — о проекте: что делает OneGlass, как работает, две версии, лицензия;
  - `/app` — сама программа, интерфейс повторяет окно настольной OneGlass;
  - `/download` — скачивание самого нового `OneGlass-X.Y.Z-x64.msi` из `../dist`.
- **backend/** — Rust, Axum 0.8. Распознавание и описание **не скопированы**: сервер
  подключает `../src/detector.rs` и `../src/analysis.rs` через `#[path]`.
  Поэтому сайт и программа считают одинаково.

## Запуск в Docker

```sh
cd OneGlassWeb
docker compose up --build
```

Сайт: <http://localhost:3000>. Остановить: `docker compose down`.

Папка `../dist` подключена к контейнеру сайта только для чтения. Новый MSI
(`installer/build_msi.ps1`) появляется на сайте без пересборки: версия и размер на главной
берутся из имени и размера файла.

Первая сборка backend идёт 5–10 минут. Docker скачивает ONNX Runtime и собирает Rust.
Модель `../models/rfdetr-small.onnx` и `classes.txt` копируются в образ.
Поэтому backend собирается из корня репозитория (`context: ..` в `docker-compose.yml`),
а в контекст сборки попадают только нужные файлы (`backend/Dockerfile.dockerignore`).

## Как устроено

```
браузер ──► frontend :3000 ──/api/*──► backend :8080 (только внутри сети Docker)
```

Браузер обращается только к сайту. Next.js передаёт запросы `/api/*` на Rust-сервер
(`frontend/src/app/api/[...path]/route.ts`, адрес — переменная `BACKEND_URL`).

API сервера:

| Запрос | Что делает |
|---|---|
| `GET /api/health` | проверка, что сервер жив |
| `POST /api/preview` (поле `file`) | JPEG-превью снимка до 2048 px. Браузер сам не показывает TIFF |
| `POST /api/analyze` (поля `uv`, `green`, `red`) | все объекты с уверенностью ≥ 5 % |
| `POST /api/describe` (`{detections, threshold}`) | сводка и описание для выбранного порога |

Ползунок порога фильтрует объекты в браузере. Сводку и описание сайт запрашивает у сервера,
потому что их строит тот же код, что в программе.

## Разработка без Docker

```sh
# backend: модель ищется в models/ рядом с exe или в текущей папке,
# поэтому сервер запускается из корня репозитория
cd OneGlassWeb/backend
cargo build --release
cd ../..
C:/Users/warma/rust-target/oneglass-web/release/oneglass-server.exe

# frontend (в другом окне)
cd OneGlassWeb/frontend
npm install
npm run dev
```

На Windows папка сборки Rust вынесена из OneDrive (`backend/.cargo/config.toml`).

## Выкладка на сервер

Нужен VPS: Ubuntu 22.04/24.04 или Debian 12, процессор **x86-64**, от 2 ГБ памяти и от 20 ГБ диска.

```sh
# из Git Bash, в папке OneGlassWeb
deploy/deploy.sh root@IP              # сайт по http://IP
deploy/deploy.sh root@IP oneglass.kz  # сайт по https://oneglass.kz (A-запись домена указывает на IP)
```

Скрипт собирает образы на этом компьютере, копирует их на сервер в `/opt/oneglass`,
кладёт туда самый новый MSI из `../dist` и запускает `deploy/docker-compose.yml`.
Снаружи открыт только Caddy (порты 80 и 443). С доменом Caddy сам получает HTTPS-сертификат.
Повторный запуск скрипта обновляет сайт. Вход по ключу `~/.ssh/oneglass_vps`.

### Текущий сервер (NVIDIA Brev)

Сайт: <https://34-185-214-176.sslip.io>. Имя `*.sslip.io` указывает на IP сервера и нужно
для HTTPS: новые Chrome и Edge не открывают сайты по голому `http://IP`.
В Brev открыты порты 80 и 443 (Cloud Firewall Ports). Обновить сайт:

```sh
deploy/deploy.sh oneglass-brev 34-185-214-176.sslip.io
```

`oneglass-brev` — запись в `~/.ssh/config` (SSH через `global.prd.ga.run.brev.nvidia.com:30985`).
Если после остановки сервера сменится IP, поменяйте адрес в имени sslip.io.
