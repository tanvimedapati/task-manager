# Task Manager Frontend

A React and TypeScript dashboard for the [Task Manager API](../README.md).

## Requirements

Node.js 22.22.2+ or 24.15.0+, with npm. Check with `node --version`.

If Node 24 is unpacked at `~/.local/node-24`, put it first in the current shell:

```bash
export PATH="$HOME/.local/node-24/bin:$PATH"
```

## Install and run

Start the backend from the repository root (`cargo run`), then in another shell:

```bash
cd frontend
npm ci
npm run dev
```

Open <http://localhost:5173>. Over VS Code Remote, forward port 5173 and open the same address.

## The development proxy

The browser calls `/api/...`. Vite forwards it to `http://127.0.0.1:3000`, removing `/api`, so
the backend needs no CORS settings and its routes are unchanged. To use a backend elsewhere:

```bash
API_PROXY_TARGET=http://127.0.0.1:3001 npm run dev
```

**Development only.** The proxy exists only in the Vite server. `npm run build` produces static
files in `dist/` that would need their own web server or reverse proxy providing `/api`.

**Network exposure.** The dev server listens on `0.0.0.0` and the API has no authentication, so
anyone who can reach port 5173 can read, change and delete tasks. Use it on a trusted network,
or run `npm run dev -- --host 127.0.0.1`; VS Code port forwarding still works.

If you browse to the machine by hostname and Vite says the host is not allowed, use `localhost`
through a forwarded port, or its IP address.

## Test and build

```bash
npm run typecheck   # TypeScript
npm test            # component and API client tests, with a fake server
npm run build       # type check and production build
```

There is no separate linter; TypeScript runs in strict mode with unused-code checks.
