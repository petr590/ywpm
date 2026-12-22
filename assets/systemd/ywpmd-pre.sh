#!/bin/sh
FLAG_FILE="$1/ywpm-boot.flag"
ENV_FILE="$1/ywpm.env"

if [ ! -f "$FLAG_FILE" ]; then
    echo "YWPM_BOOT_FLAG=--boot" > "$ENV_FILE"
    touch "$FLAG_FILE"
else
    echo "YWPM_BOOT_FLAG=" > "$ENV_FILE"
fi
