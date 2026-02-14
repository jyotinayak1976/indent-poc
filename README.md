
# Indent POC – Rust-based ERP Workflow (No DB First, DB Later)

A **proof-of-concept ERP Indent service** built in **Rust** to demonstrate how core business workflows can be **designed, tested, and evolved without starting with a database**, and later backed by **SQLite** with zero domain changes.

This project intentionally focuses on **architecture clarity** over framework magic.

---

## Why this project exists

In most enterprise systems, teams:

* Start with a database schema
* Build CRUD around tables
* Struggle later to change workflows

This POC demonstrates the **opposite approach**:

> **Model the business first. Persist later.**

You can:

* Design an **Indent lifecycle**
* Test business rules fully in memory
* Swap persistence (In-Memory → SQLite) without touching domain logic

This pattern is ideal for:

* ERP systems
* Financial workflows
* Approval-driven processes
* Compliance-heavy domains

---

## Key Concepts Demonstrated

* **Domain-Driven Design (lightweight)**
* **Repository Pattern**
* **In-memory testing without DB**
* **Persistence swap (InMemory → SQLite)**
* **Async Rust with Axum**
* **Clean separation of concerns**

---

## Architecture Overview

```
src/
├── api/                # HTTP routes (Axum)
│   └── indent_routes.rs
│
├── application/        # Use cases / services
│   └── indent_service.rs
│
├── domain/             # Core business models
│   └── indent.rs
│
├── repository/         # Persistence abstractions
│   ├── indent_repo.rs
│   ├── in_memory_indent_repo.rs
│   └── sqlite_indent_repo.rs
│
├── state.rs            # AppState wiring
├── main.rs             # Application bootstrap
```

**Important rule followed:**
👉 The `domain` layer knows **nothing** about databases, HTTP, or Axum.

---

## Indent Lifecycle (Current)

1. Create Indent
2. Persist (in-memory or SQLite)
3. Retrieve Indent
4. Approve Indent

This mirrors a real ERP purchase indent flow.

---

## Tech Stack

* **Rust**
* **Axum** (HTTP server)
* **Tokio** (async runtime)
* **SQLite** (via `sqlx`)
* **UUID** for identifiers
* **Serde** for JSON

---

## Running the Project

### Prerequisites

* Rust (stable)
* Cargo

### Run

```bash
cargo run
```

Server starts on:

```
http://localhost:3000
```

---

## API Usage

### Create Indent

```bash
curl -X POST http://localhost:3000/indents \
  -H "Content-Type: application/json" \
  -d "{\"org_id\":\"11111111-1111-1111-1111-111111111111\",\"requester_id\":\"22222222-2222-2222-2222-222222222222\",\"purpose\":\"Test indent\"}"
```

Response:

```json
"019c5b2b-24cb-7fa2-bbd4-51a385ce9368"
```

---

### Get Indent

```bash
curl http://localhost:3000/indents/{indent_id}
```

---

### Approve Indent

```bash
curl -X POST http://localhost:3000/indents/{indent_id}/approve
```

---

## Why SQLite was added later

The project intentionally started with:

* `InMemoryIndentRepo`

Once the behavior was validated:

* `SqliteIndentRepo` was added
* **No domain or service changes required**

This proves:

* Business logic is stable
* Persistence is a replaceable concern

---

## What this POC intentionally avoids

* ORMs that leak DB concerns into domain
* Fat controllers
* Schema-first design
* Premature optimization

---

## Ideal Next Extensions

This codebase is ready for:

* Transactions
* Approval audit trails
* Role-based approval
* Multi-tenant org isolation
* Event sourcing
* SAP-style document numbering
* Migration to Postgres

---

## Who this is for

* Architects designing workflow-heavy systems
* Engineers learning **clean Rust backend architecture**
* Teams tired of CRUD-first designs

---

## Philosophy

> **If your business logic cannot run without a database, you don’t understand your business yet.**

This repository is a small but concrete step toward fixing that.

---

## License

MIT 

