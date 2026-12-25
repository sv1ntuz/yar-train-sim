#!/bin/sh
# Запуск: ./run.sh, затем открыть http://localhost:8080
cd "$(dirname "$0")" && exec python3 -m http.server "${1:-8080}" --bind 127.0.0.1
