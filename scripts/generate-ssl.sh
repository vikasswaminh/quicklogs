#!/bin/bash
# Generate self-signed SSL certificates for development
# For production, use Let's Encrypt or your CA

set -e

DOMAIN=${1:-localhost}
OUTPUT_DIR="nginx/ssl"

echo "Generating SSL certificates for $DOMAIN..."

mkdir -p $OUTPUT_DIR

# Generate private key
openssl genrsa -out $OUTPUT_DIR/key.pem 2048

# Generate certificate
openssl req -new -x509 -key $OUTPUT_DIR/key.pem -out $OUTPUT_DIR/cert.pem -days 365 \
    -subj "/C=US/ST=State/L=City/O=Organization/CN=$DOMAIN"

echo "✓ SSL certificates generated in $OUTPUT_DIR/"
echo "  - cert.pem"
echo "  - key.pem"
