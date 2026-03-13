# Slido Clone

A lightweight polling/Q&A API built with Rust, Axum, and SQLite.

## Features

- Owner registration and JWT authentication
- Create and manage rooms
- Add questions with options
- Voters can join rooms and cast votes

## Stack

- **Axum** — HTTP framework
- **SQLx** — async SQLite driver with migrations
- **bcrypt** — password hashing
- **jsonwebtoken** — JWT auth

## Getting Started

```bash
# Set up environment
cp .env.example .env  # add DATABASE_URL and SECRET_KEY

# Run migrations and start the server
cargo run
```

## API Routes

| Method | Route | Auth | Description |
|--------|-------|------|-------------|
| POST | `/owners/register` | No | Register a new owner |
| POST | `/owners/login` | No | Login and get JWT |
| POST | `/rooms` | Yes | Create a room |
| GET | `/rooms` | Yes | Get your rooms |
| GET | `/rooms/:link` | No | Get room by link |
| POST | `/rooms/:link/join` | No | Join a room as a voter |
