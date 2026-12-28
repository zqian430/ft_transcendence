# Project name (optional, useful for prefixing container names)
COMPOSE = docker compose
HOOKS = .githooks

.PHONY: all hooks build up dev down restart logs clean fclean backup restore

# Default behavior when running just "make"
all: hooks build

# Set up local Git hooks and auto-setup remote tracking branches
hooks:
	@git config core.hooksPath $(HOOKS) 2>/dev/null || true
	@git config push.autoSetupRemote true 2>/dev/null || true
	@chmod +x $(HOOKS)/* 2>/dev/null || true

# Force a rebuild and restart the containers
build: secrets/google_client_secret.txt secrets/jwt_private.pem secrets/jwt_public.pem secrets/internal_api_secret.txt secrets/smtp_password.txt
	@mkdir -p backups
	$(COMPOSE) up --build -d

# Start the containers in the background (detached)
up: secrets/google_client_secret.txt secrets/jwt_private.pem secrets/jwt_public.pem secrets/internal_api_secret.txt secrets/smtp_password.txt
	@mkdir -p backups
	$(COMPOSE) up -d

# Development: admin-server is rebuilt in a few seconds each time one of its files is saved
# (docker-compose.dev.yml). "make build" goes back to the release version
dev: secrets/google_client_secret.txt secrets/jwt_private.pem secrets/jwt_public.pem secrets/internal_api_secret.txt secrets/smtp_password.txt
	@mkdir -p backups
	$(COMPOSE) -f docker-compose.yml -f docker-compose.dev.yml up --build -d

# Optional Google login secret: empty file if missing, so compose can start
secrets/google_client_secret.txt:
	@mkdir -p secrets
	@touch $@

# Optional SMTP password: empty file if missing (emails then go to Mailpit)
secrets/smtp_password.txt:
	@mkdir -p secrets
	@touch $@

# Game login tokens: key pair generated once per machine (never shared)
secrets/jwt_private.pem:
	@mkdir -p secrets
	openssl genpkey -algorithm ed25519 -out $@
	@chmod 644 $@

secrets/jwt_public.pem: secrets/jwt_private.pem
	openssl pkey -in $< -pubout -out $@

# game-server -> admin-server internal calls: random shared secret, generated once
secrets/internal_api_secret.txt:
	@mkdir -p secrets
	openssl rand -hex -out $@ 32
	@chmod 644 $@

# Stop and remove the containers and networks
down:
	$(COMPOSE) down

# Restart the entire stack
restart: down up

# Show live logs (Ctrl+C to exit)
logs:
	$(COMPOSE) logs -f

# Save the database now (it is also saved automatically once a day)
backup:
	$(COMPOSE) exec backup backup.sh

# Restore the newest backup, or a given one: make restore FILE=db_....dump
restore:
	$(COMPOSE) exec backup restore.sh $(FILE)
	$(COMPOSE) restart admin-server

# Remove stopped containers and unused networks
clean:
	$(COMPOSE) down --remove-orphans

# Full cleanup: remove containers, networks AND volumes (WARNING: deletes the database!)
fclean:
	$(COMPOSE) down -v --remove-orphans