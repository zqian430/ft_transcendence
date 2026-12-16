#!/bin/bash
# save the whole database into one file in /backups
set -e
umask 077 # the file holds emails and password hashes: root only

export PGHOST="$POSTGRES_HOST" PGPORT="$POSTGRES_PORT"
export PGUSER="$POSTGRES_USER" PGDATABASE="$POSTGRES_DB"
PGPASSWORD="$(cat "$POSTGRES_PASSWORD_FILE")"
export PGPASSWORD

# never save an empty database: it would become the newest backup
users="$(psql -tAc 'SELECT count(*) FROM users')"
if [ "$users" -eq 0 ]; then
    echo "no user in the database, nothing to back up"
    exit 0
fi

file="/backups/db_$(date -u +%Y-%m-%d_%H-%M-%S).dump"
# write under a temporary name: a half-written file is never taken for a backup
pg_dump --format=custom --file="$file.tmp"
mv "$file.tmp" "$file"
echo "backup saved: $(basename "$file")"

# delete the backups that are 7 days old or more
find /backups -name 'db_*.dump' -mtime +6 -delete