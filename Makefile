.PHONY: help build up down logs migrate seed clean dev-backend dev-frontend test

help: ## Show this help message
	@echo 'Usage: make [target]'
	@echo ''
	@echo 'Targets:'
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {printf "  %-20s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

build: ## Build all Docker images
	docker-compose build

up: ## Start all services
	docker-compose up -d

down: ## Stop all services
	docker-compose down

logs: ## View logs from all services
	docker-compose logs -f

migrate: ## Run database migrations
	docker-compose exec backend sqlx migrate run

seed: ## Seed database with test data
	@echo "Seeding database..."
	docker-compose exec postgres psql -U edgeai -d edgeai -f /docker-entrypoint-initdb.d/seed.sql

clean: ## Remove all containers and volumes
	docker-compose down -v
	docker system prune -f

dev-backend: ## Run backend in development mode
	cd backend && cargo watch -x run

dev-frontend: ## Run frontend in development mode
	cd frontend && npm run dev

test: ## Run all tests
	cd backend && cargo test
	cd frontend && npm test

lint: ## Run linting
	cd backend && cargo clippy
	cd frontend && npm run lint

format: ## Format code
	cd backend && cargo fmt
	cd frontend && npm run format

psql: ## Open PostgreSQL shell
	docker-compose exec postgres psql -U edgeai -d edgeai

status: ## Check service status
	@echo "Service Status:"
	@docker-compose ps
