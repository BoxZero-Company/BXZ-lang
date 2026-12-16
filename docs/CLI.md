# BXZ-LANG CLI 1.4.2

| Command | Description |
|---|---|
| `bxz` | Start the REPL |
| `bxz --help` | Show help |
| `bxz --version` | Show version |
| `bxz --about` | Show build information |
| `bxz FILE.bxz` | Execute a source file |
| `bxz run FILE.bxz` | Execute a source file |
| `bxz check FILE.bxz` | Validate without executing |
| `bxz repl` | Start interactive mode |
| `bxz --server` | Start the local development server |
| `bxz --server --port 9090` | Start the server on a custom port |

The development server supports `GET /` and `GET /health`. It binds to `127.0.0.1`.
