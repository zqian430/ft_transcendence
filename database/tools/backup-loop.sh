#!/bin/bash
# every 10 minutes: make a backup if there is none from the last 24 hours
while true; do
    if [ -z "$(find /backups -name 'db_*.dump' -mmin -1440)" ]; then
        backup.sh || echo "backup failed, next try in 10 minutes"
    fi
    sleep 600
done