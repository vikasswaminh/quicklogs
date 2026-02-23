#!/bin/bash
set -e

echo "EdgeAI Telemetry - Production Setup Script"
echo "==========================================="

# Check prerequisites
command -v docker >/dev/null 2>&1 || { echo "Docker is required but not installed."; exit 1; }
command -v docker-compose >/dev/null 2>&1 || { echo "Docker Compose is required but not installed."; exit 1; }

# Generate secrets if .env doesn't exist
if [ ! -f .env ]; then
    echo "Creating .env file..."
    
    DB_PASSWORD=$(openssl rand -base64 32 | tr -d /=+ | cut -c1-25)
    JWT_SECRET=$(openssl rand -base64 64)
    
    cat > .env << EOF
# Auto-generated on $(date)
DB_USER=edgeai
DB_PASSWORD=$DB_PASSWORD
DB_NAME=edgeai
JWT_SECRET=$JWT_SECRET
SERVER_PORT=8080
SERVER_HOST=0.0.0.0
INGESTION_RATE_LIMIT_PER_MINUTE=10000
INGESTION_SUMMARIZATION_WINDOW_SECONDS=60
INGESTION_COMPRESSION_THRESHOLD=0.7
VITE_API_URL=/api/v1
VITE_WS_URL=ws://localhost:8080/ws
EOF
    
    echo "✓ Created .env with secure passwords"
else
    echo "✓ .env file already exists"
fi

# Create SSL directory
mkdir -p nginx/ssl

# Check for SSL certificates
if [ ! -f nginx/ssl/cert.pem ]; then
    echo "⚠️  SSL certificates not found in nginx/ssl/"
    echo "   Generate with: ./scripts/generate-ssl.sh"
fi

# Pull images
echo "Pulling Docker images..."
docker-compose pull

# Build services
echo "Building services..."
docker-compose build --no-cache

# Start database first for migrations
echo "Starting database..."
docker-compose up -d postgres

# Wait for database
sleep 5

# Run migrations
echo "Running database migrations..."
docker-compose exec -T postgres psql -U edgeai -d edgeai -f /docker-entrypoint-initdb.d/001_initial_schema.sql

# Seed initial data
echo "Seeding initial data..."
docker-compose exec -T postgres psql -U edgeai -d edgeai -f /scripts/seed.sql

# Start all services
echo "Starting all services..."
docker-compose up -d

echo ""
echo "==========================================="
echo "Setup complete!"
echo ""
echo "Access points:"
echo "  Dashboard: http://localhost"
echo "  API:       http://localhost/api/v1/health"
echo "  Prometheus: http://localhost:9090"
echo ""
echo "Default credentials:"
echo "  Email: admin@example.com"
echo "  Password: admin123"
echo ""
echo "⚠️  IMPORTANT: Change default password after first login!"
echo "==========================================="
