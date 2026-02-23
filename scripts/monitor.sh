#!/bin/bash
# Simple monitoring script

echo "EdgeAI Telemetry - System Status"
echo "================================"

# Check container status
echo ""
echo "Container Status:"
docker-compose ps

# Check health endpoints
echo ""
echo "Health Checks:"

check_health() {
    local name=$1
    local url=$2
    if curl -sf $url > /dev/null 2>&1; then
        echo "  ✓ $name: Healthy"
    else
        echo "  ✗ $name: Unhealthy"
    fi
}

check_health "Backend" "http://localhost:8080/api/v1/health"
check_health "Nginx" "http://localhost/api/v1/health"
check_health "Frontend" "http://localhost/"

# Check disk usage
echo ""
echo "Disk Usage:"
df -h | grep -E '(Filesystem|/dev/)'

# Check memory
echo ""
echo "Memory Usage:"
free -h 2>/dev/null || echo "  (Not available on this system)"

# Check database size
echo ""
echo "Database Size:"
docker-compose exec -T postgres psql -U edgeai -c "SELECT pg_size_pretty(pg_database_size('edgeai'));" 2>/dev/null || echo "  (Database not accessible)"

echo ""
echo "================================"
