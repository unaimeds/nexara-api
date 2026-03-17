# Nexara API

Rust API for invite-only community platform.

Note that the project was not intended to be made public therefore has no documentation.

## How to run

Before building and running the API you need to have a running postgres instance.

1. Copy `.env.example` to `.env` and change the database url option
2. Copy `config.toml.example` to `config.toml` and adjust it to your needs
3. Download [sqlx-cli](https://lib.rs/crates/sqlx-cli) then run command below in root directory:

```sh
sqlx migrate run
```

4. Generate two key pairs for JWT signing/verifying

```sh
./scripts/generate_keys.sh
```

5. Start the development server

```sh
cargo run
```
