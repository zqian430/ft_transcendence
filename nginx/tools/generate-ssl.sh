#!/bin/sh
set -e

SSL_DIR="/etc/nginx/ssl"
CERT_FILE="$SSL_DIR/transcendence.crt"
KEY_FILE="$SSL_DIR/transcendence.key"

# Read environment variables with fallback values
DOMAIN=${DOMAIN_NAME:-localhost}
C=${SSL_COUNTRY:-FR}
ST=${SSL_STATE:-IDF}
L=${SSL_CITY:-Lyon}
O=${SSL_ORGANIZATION:-42}
OU=${SSL_ORG_UNIT:-ft_transcendence}

# Renew the certificate when it expires within 30 days (in seconds)
RENEW_BEFORE=2592000

if [ ! -f "$CERT_FILE" ] \
    || ! openssl x509 -checkend "$RENEW_BEFORE" -noout -in "$CERT_FILE" > /dev/null; then
    echo "-> Generating a self-signed SSL certificate for: $DOMAIN"
    openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
        -keyout "$KEY_FILE" \
        -out "$CERT_FILE" \
        -subj "/C=$C/ST=$ST/L=$L/O=$O/OU=$OU/CN=$DOMAIN"
    chmod 600 "$KEY_FILE"
    chmod 644 "$CERT_FILE"
    echo "-> Certificate and key generated in $SSL_DIR."
else
    echo "-> Valid SSL certificate found, skipping generation."
fi