# CampusLife 后端（project/backend）

> Rust + Axum + Tokio + SQLx + PostgreSQL/pgvector。当前为**空骨架**，尚未实现任何业务。

## 当前状态

- `src/main.rs` 仅有 `fn main() { println!("Hello, world!"); }`。
- `src/lib.rs`、`config.rs`、`error.rs`、`state.rs` 以及 `api/`、`application/`、`domain/`、`infrastructure/`、`worker/` 下的文件均为空。
- `src/infrastructure/moc.rs` 命名疑为 `mod.rs` 笔误，且 `lib.rs` 未声明任何模块。
- `database/compose.yaml` 为空占位；`migrations/` 仅有一个 0 字节、非法的中文占位文件。
- `tests/`、`scripts/` 为空目录。

## 依赖

以 `Cargo.toml` 为准：axum、tokio、tower-http、serde、serde_json、sqlx（postgres/pgvector/migrate 等）、pgvector、reqwest、async-trait、uuid、chrono、anyhow、thiserror、tracing/tracing-subscriber、dotenvy。版本以 `Cargo.lock` 为准。

> 注意：当前 `Cargo.toml` 未声明任何 PDF/DOCX 解析或 MIME 嗅探依赖。

## 配置

必需环境变量尚未在代码中实现（`config.rs` 为空）。预期包括 `DATABASE_URL`、模型与 Embedding 服务的地址/密钥/模型名、上传目录等；真实密钥只能放在后端环境变量，不得提交。

## 构建与检查

```powershell
cd project/backend
cargo fmt --all --check
cargo check --locked
cargo test --locked
```

依赖已缓存时可离线执行 `cargo check --offline`；新增依赖需要网络。

详细架构与接口契约见 `project/docs/architecture.md` 与 `project/docs/api.md`。