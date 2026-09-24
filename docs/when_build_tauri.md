tauriをビルドする際にcargo単体でビルドすると、フロント部分がビルドされないので、必ずnpmかtauri cli経由でビルドすること。

```bash
# NG...
cargo build --release
```

```bash
# OK!
cargo tauri build

```
