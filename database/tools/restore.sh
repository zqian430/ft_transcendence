#!/bin/bash
# put a backup back into the database: the newest one, or the one given
set -e

export PGHOST="$POSTGRES_HOST" PGPORT="$POSTGRES_PORT"
export PGUSER="$POSTGRES_USER" PGDATABASE="$POSTGRES_DB"
PGPASSWORD="$(cat "$POSTGRES_PASSWORD_FILE")"
export PGPASSWORD

name="$1"
if [ -z "$name" ]; then
    # the date is in the name, so the last name is the newest backup
    name="$(find /backups -name 'db_*.dump' -printf '%f\n' | sort | tail -n 1)"
fi
if [ -z "$name" ] || [ ! -f "/backups/$name" ]; then
    echo "backup not found: ${name:-the backups folder is empty}" >&2
    exit 1
fi

# one transaction: if anything fails, the database stays as it was
pg_restore --clean --if-exists --single-transaction --dbname="$PGDATABASE" "/backups/$name"
echo "database restored from $name"