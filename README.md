# Job Matching Platform

Async Rust service built with Actix-web and SQLx (SQLite) that manages jobs and candidates, then returns the best job matches per candidate based on overlapping skills.

## Prerequisites
- Rust toolchain
- SQLite (bundled with SQLx; no external server required)

## Setup
1. Install deps and fetch crates:
   ```bash
   cargo fetch
   ```
2. Run migrations (includes seed data: 3 jobs, 3 candidates):
   ```bash
   cargo sqlx migrate run
   ```
   If `cargo-sqlx` is not installed, you can also just run the server once; it will apply migrations automatically.

## Run the server
```bash
cargo run
```
Server binds to `127.0.0.1:8080` and uses `sqlite://job_matching.db` by default.

## API
All endpoints use/return JSON.

- `GET /jobs` — list jobs  
- `GET /jobs/{id}` — fetch job  
- `POST /jobs` — create job  
- `PUT /jobs/{id}` — update job  
- `DELETE /jobs/{id}` — delete job  
- `GET /candidates` — list candidates  
- `GET /candidates/{id}` — fetch candidate  
- `POST /candidates` — create candidate  
- `PUT /candidates/{id}` — update candidate  
- `DELETE /candidates/{id}` — delete candidate  
- `GET /candidates/{id}/matches?top_n=N` — top N matches (default 5) sorted by match score (shared skills count)

### Sample payloads
Create job:
```bash
curl -X POST http://localhost:8080/jobs \
  -H "Content-Type: application/json" \
  -d '{"title":"Rust Backend Engineer","description":"APIs","required_skills":["rust","tokio","sql"]}'
```

Create candidate:
```bash
curl -X POST http://localhost:8080/candidates \
  -H "Content-Type: application/json" \
  -d '{"name":"Taylor","skills":["rust","docker","sql"]}'
```

Fetch matches (top 5 by default):
```bash
curl http://localhost:8080/candidates/1/matches?top_n=5
```

## Testing
```bash
cargo test
```

## Project notes
- Input validation: non-empty title/name; skills arrays must not be empty and cannot contain blank strings.
- Database access is async via SQLx pool; migrations are applied on startup.
- Match score = count of overlapping skills (case-insensitive comparison, original casing returned).
