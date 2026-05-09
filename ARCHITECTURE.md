# CRM Backend Architecture

## Chosen approach

- **Architecture style:** modular monolith
- **Code organization:** feature-oriented, vertical-slice style
- **Framework:** Axum
- **Runtime:** Tokio

## Why this approach

This project is:

- small in scope
- built by one developer
- primarily a learning project for Rust

Because of that, the goal is to keep the backend:

- simple
- easy to understand
- easy to change
- free from unnecessary abstraction

We are **not** using full clean architecture because it would likely introduce too much ceremony for this project size.

## What modular monolith means here

The backend will be:

- one application
- one deployable service
- one codebase
- likely one database

Different parts of the domain will live in separate modules, but everything remains inside one backend service.

## What vertical-slice style means here

The code will be organized by **feature**, not by global technical layer.

Instead of this:

```text
src/
  handlers/
  services/
  repos/
  models/
```

We prefer this:

```text
src/
  features/
    contacts/
      handler.rs
      service.rs
      repo.rs
      model.rs
    companies/
      handler.rs
      service.rs
      repo.rs
      model.rs
```

This keeps each feature localized and easier to work on.

## High-level design principles

1. **Keep handlers thin**
   - parse requests
   - call application logic
   - return responses

2. **Keep business logic in services**
   - validation that belongs to the domain
   - orchestration of repository calls
   - business rules

3. **Keep database logic in repositories**
   - SQL queries
   - persistence details
   - mapping database rows to Rust structs

4. **Prefer concrete types first**
   - avoid traits and abstraction until clearly needed

5. **Refactor only when complexity appears**
   - start simple
   - evolve structure as the app grows

## Suggested folder structure

```text
src/
  main.rs
  app.rs
  config.rs
  db.rs
  error.rs

  http/
    router.rs
    middleware.rs

  integrations/
    auth/
      mod.rs
      jwt.rs
    email/
      mod.rs
      client.rs
    storage/
      mod.rs
      s3.rs

  features/
    auth/
      mod.rs
      handler.rs
      service.rs
      repo.rs
      model.rs
    contacts/
      mod.rs
      handler.rs
      service.rs
      repo.rs
      model.rs
    companies/
      mod.rs
      handler.rs
      service.rs
      repo.rs
      model.rs
    deals/
      mod.rs
      handler.rs
      service.rs
      repo.rs
      model.rs
```

## Responsibilities

### `main.rs`
- application entry point
- initialize config, database, router, and server

### `app.rs`
- shared application wiring
- app state construction

### `config.rs`
- environment-based configuration

### `db.rs`
- database pool setup

### `error.rs`
- shared application error types
- HTTP error conversion where needed

### `http/router.rs`
- compose routes from all features

### `http/middleware.rs`
- shared middleware such as logging, auth extraction, request tracing

### `integrations/*`
- wrappers around external services or third-party libraries
- isolate implementation details for things like JWT, email, storage, payments, queues, or Redis
- keep feature code focused on business behavior instead of vendor-specific details

### `features/*/handler.rs`
- Axum route handlers
- request/response DTOs

### `features/*/service.rs`
- business logic for that feature

### `features/*/repo.rs`
- database access for that feature

### `features/*/model.rs`
- feature-specific domain/data structs

## Where external library wrappers go

External library wrappers should usually live in `src/integrations/`.

Examples:

- JWT helpers
- email clients
- S3/storage adapters
- payment provider wrappers
- Redis or queue clients

Use this rule:

- if the code represents **business/domain behavior**, put it in `features/`
- if the code represents **communication with an external system or library**, put it in `integrations/`

This keeps feature modules clean and prevents third-party concerns from spreading across the codebase.

## Example request flow

```text
HTTP Request
  -> handler
  -> service
  -> repository
  -> database
  -> response
```

## Testing strategy

Prefer:

- integration tests for HTTP routes
- focused unit tests for business logic
- database tests where persistence behavior matters

Avoid excessive abstraction only for the sake of mocking.

## Future evolution

If the app grows, this structure can evolve naturally by:

- adding more feature modules
- extracting shared utilities only when duplication becomes real
- introducing traits only when multiple implementations are actually needed

## Summary

We are choosing a **modular monolith** with **feature-oriented vertical slices** because it gives the best balance of:

- simplicity
- maintainability
- learning value
- low overengineering

This should be a strong starting point for a small Rust CRM backend.
