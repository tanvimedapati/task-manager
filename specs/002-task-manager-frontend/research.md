# Research: Task Manager Frontend

| Topic | Decision | Reason | Alternatives rejected |
|-------|----------|--------|-----------------------|
| Node | 24 LTS, installed in the user's home | Current Vite and Vitest need Node 22 or later; the system had Node 18 without npm (maintainer approved) | Ubuntu `npm` with Node 18: older tools on an end-of-life runtime |
| State | React state in one `useTasks` hook | One list and one screen | State or data-fetching libraries |
| Styling | One plain CSS file with custom properties | Small design, no build extras | CSS frameworks, component kits |
| Dialogs | Native `<dialog>` with `showModal` | Focus trapping and Escape come with the browser | Modal library, `window.confirm` |
| Tests | Vitest, jsdom, Testing Library, a fake `fetch` | Shares the Vite config; tests behaviour a user sees | Jest; a browser runner (needs browser downloads) |
| Lint | None added; strict TypeScript with unused checks | Avoid extra dependencies | ESLint |
| Proxy target | `http://127.0.0.1:3000`, overridable with `API_PROXY_TARGET` | Lets a second backend be used without stopping another one | CORS on the backend |

## Findings about the API

- Length limits count Unicode scalar values, so the browser counts code points, not
  `String.length`, and does not use `maxlength`.
- "Blank" means only Unicode `White_Space`; JavaScript's `trim` differs, so a regular expression
  with that property is used.
- `PUT` needs at least one field, so an unchanged form sends nothing.
- When the backend is down, the dev proxy answers with a 5xx that has no JSON error body. The
  client treats that as "unavailable", unlike the backend's own JSON 500.
