# Brewery Backend (`brewery-backend`)

A Rust-based REST API service for managing end-to-end brewery production operations—from raw ingredient procurement and FIFO inventory lots to recipe formulation, yeast lifecycle tracking, brewhouse & fermentation telemetry, quality assurance, packaging, and sales fulfillment.

Built with **[Salvo](https://salvo.rs/)** (`0.94`), **[SeaORM](https://www.sea-ql.org/SeaORM/)** (`1.x`), and **PostgreSQL**.

---

## Documentation

All project specifications, schema definitions, architecture notes, implementation plans, and API contracts live in [`docs/`](./docs):

| Document | Description |
| :--- | :--- |
| [Database Overview](./docs/OVERVIEW.md) | High-level domain guide to the 32-table Brewery Production Database, functional modules, relationships, and traceability use cases. |
| [Database Schema (DBML)](./docs/SCHEME.dbml) | Complete DBML definition of all 32 tables, 159 fields, and 37 foreign-key relationships. |
| [Product Requirements (PRD)](./docs/PRD.md) | Product objectives, user personas, functional requirements across all 8 modules, non-functional requirements, and scope. |
| [System Architecture](./docs/ARCHITECURE.md) | Tech stack, request/middleware flow, layered project layout, module ER diagram, transactional design, and security architecture. |
| [Implementation Plan](./docs/PLAN.md) | Phased roadmap (Phases 0–7) from the auth baseline to full migrations, `/api/v1/*` endpoints, traceability, and tests. |
| [API Documentation](./docs/API_DOCS.md) | REST API reference covering auth (`/api/login`, `/api/users`), `/api/v1` pagination/filtering/error conventions, and all 32 domain resources. |

---

## Tech Stack

- **Web Framework**: Salvo (`oapi`, `jwt-auth`, `cors`, `rustls`, `logging`, `cookie`, `test`)
- **Database & ORM**: PostgreSQL + SeaORM + `sea-orm-migration`
- **Auth & Security**: JWT (`jsonwebtoken`), Argon2 password hashing (`argon2`), request validation (`validator`)
- **Configuration & Logging**: `dotenvy` + `figment` (`.env` / environment variables), `tracing` + `tracing-appender`

---

## Quick Start

### 1. Prerequisites
- Rust toolchain (`1.94+`, edition `2024`)
- PostgreSQL instance running and accessible
- Optional: `sea-orm-cli` (`cargo install sea-orm-cli`)

### 2. Configuration
Copy [`.env.example`](./.env.example) to `.env` and update the environment variables:

```bash
cp .env.example .env
```

Key variables in `.env`:
- `DATABASE_URL=postgresql://...` (also used by `sea-orm-cli` / migrations)
- `JWT_SECRET=...`, `JWT_EXPIRY=3600`
- `LISTEN_ADDR=127.0.0.1:8008`

### 3. Run Database Migrations
Run SeaORM migrations (see [`migration/README.md`](./migration/README.md)):

```bash
sea-orm-cli migrate up
```

The initial migration seeds a default user (`username: zhangsan`, `password: 123`) for `POST /api/login`.

### 4. Run & Test

```bash
# Start the API server
cargo run

# Run tests
cargo test
```

### 5. Interactive API Docs
Once the server is running (default `http://127.0.0.1:8008`):
- **Scalar UI**: `http://127.0.0.1:8008/scalar`
- **OpenAPI JSON**: `http://127.0.0.1:8008/api-doc/openapi.json`
