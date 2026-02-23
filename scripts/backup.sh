#!/bin/bash
# Backup script for EdgeAI Telemetry

set -e

BACKUP_DIR=${BACKUP_DIR:-"./backups"}
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
RETENTION_DAYS=${RETENTION_DAYS:-7}

mkdir -p $BACKUP_DIR

echo "Starting backup at $TIMESTAMP..."

# Database backup
echo "Backing up PostgreSQL..."
docker-compose exec -T postgres pg_dump -U edgeai edgeai | gzip > $BACKUP_DIR/edgeai_db_$TIMESTAMP.sql.gz

# Configuration backup
echo "Backing up configuration..."
tar -czf $BACKUP_DIR/config_$TIMESTAMP.tar.gz .env nginx/ docker-compose.yml

echo "✓ Backup complete: $BACKUP_DIR/edgeai_db_$TIMESTAMP.sql.gz"

# Cleanup old backups
echo "Cleaning up backups older than $RETENTION_DAYS days..."
find $BACKUP_DIR -name "*.sql.gz" -mtime +$RETENTION_DAYS -delete
find $BACKUP_DIR -name "config_*.tar.gz" -mtime +$RETENTION_DAYS -delete

echo "✓ Cleanup complete"
