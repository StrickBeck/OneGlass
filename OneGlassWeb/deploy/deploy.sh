#!/usr/bin/env bash
# Выкладка OneGlass на сервер (Ubuntu или Debian, процессор x86-64).
#
#   deploy/deploy.sh root@203.0.113.10                  # VPS: сайт по http://IP
#   deploy/deploy.sh root@203.0.113.10 oneglass.kz      # VPS: сайт по https://oneglass.kz
#   deploy/deploy.sh oneglass                           # Brev: имя инстанса из ~/.brev/ssh_config
#
# Образы собираются здесь (Docker Desktop), упаковываются и копируются на сервер.
# Docker на сервере ставится сам при первом запуске. Пользователь может быть не root:
# тогда команды идут через sudo. Ключ SSH: ~/.ssh/oneglass_vps или ONEGLASS_SSH_KEY;
# если ключа нет, ssh берёт ключ из своего конфига (так работает Brev).
# Запускать из Git Bash или Linux.

set -euo pipefail

SERVER="${1:?Укажите сервер: deploy/deploy.sh root@IP [домен] или имя инстанса Brev}"
DOMAIN="${2:-}"
KEY="${ONEGLASS_SSH_KEY:-$HOME/.ssh/oneglass_vps}"
HERE="$(cd "$(dirname "$0")" && pwd)"
WEB="$(dirname "$HERE")"
DIST="$WEB/../dist"
REMOTE=/opt/oneglass

SSH_OPTS=(-o StrictHostKeyChecking=accept-new -o ServerAliveInterval=30)
if [ -f "$KEY" ]; then SSH_OPTS+=(-i "$KEY"); fi
# На сервере: S="sudo", если вошли не под root.
AS_ROOT='S=$([ "$(id -u)" -eq 0 ] || echo sudo);'
remote() { ssh "${SSH_OPTS[@]}" "$SERVER" "$AS_ROOT $1"; }
upload() { scp "${SSH_OPTS[@]}" "$@"; }

echo "== 1/5 Сборка образов"
docker compose -f "$WEB/docker-compose.yml" build

echo "== 2/5 Подготовка сервера"
remote 'uname -m' | grep -qx x86_64 || { echo "Нужен сервер x86-64: образы собраны под amd64." >&2; exit 1; }
remote 'command -v docker >/dev/null || curl -fsSL https://get.docker.com | $S sh'
remote "\$S mkdir -p $REMOTE/downloads && \$S chown -R \"\$(id -un)\" $REMOTE"
# Если включён ufw, открываем порты сайта.
remote 'if command -v ufw >/dev/null && $S ufw status | grep -q "Status: active"; then $S ufw allow 80/tcp; $S ufw allow 443; fi'

echo "== 3/5 Копирование образов (несколько сотен МБ)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
docker save oneglass-backend:latest oneglass-frontend:latest | gzip -1 > "$TMP/images.tar.gz"
upload "$TMP/images.tar.gz" "$HERE/docker-compose.yml" "$HERE/Caddyfile" "$SERVER:$REMOTE/"
remote "printf 'SITE_ADDRESS=%s\n' '${DOMAIN:-:80}' > $REMOTE/.env"

echo "== 4/5 Установщик MSI"
MSI="$(ls -1 "$DIST"/OneGlass-*-x64.msi 2>/dev/null | sort -V | tail -1 || true)"
if [ -z "$MSI" ]; then
  echo "MSI не найден в $DIST, кнопка скачивания покажет «Скоро»."
else
  NAME="$(basename "$MSI")"
  LOCAL_SIZE="$(stat -c %s "$MSI")"
  REMOTE_SIZE="$(remote "stat -c %s '$REMOTE/downloads/$NAME' 2>/dev/null || echo 0")"
  if [ "$LOCAL_SIZE" = "$REMOTE_SIZE" ]; then
    echo "$NAME уже на сервере."
  else
    upload "$MSI" "$SERVER:$REMOTE/downloads/"
  fi
fi

echo "== 5/5 Запуск"
remote "cd $REMOTE && gunzip -c images.tar.gz | \$S docker load && rm images.tar.gz \
  && \$S docker compose up -d --remove-orphans && \$S docker image prune -f >/dev/null && \$S docker compose ps"

if [ -n "$DOMAIN" ]; then
  echo "Готово: https://$DOMAIN"
elif [[ "$SERVER" == *@* ]]; then
  echo "Готово: http://${SERVER#*@}"
else
  echo "Готово: сайт слушает порт 80 на $SERVER (в Brev откройте для него туннель: Access → Using Tunnels → 80)."
fi
