# Quickstart: Validate the Frontend

Setup and commands are in [frontend/README.md](../../frontend/README.md).

With the backend and `npm run dev` running, open `http://localhost:5173` and check:

1. The counts and list match `curl http://127.0.0.1:3000/tasks`.
2. **New task** with a blank title shows a message; with a title it appears and counts rise.
3. The checkbox completes and reopens a task; the three filters follow.
4. **Edit**, empty the description, save: the description is gone.
5. **Delete**, cancel, then delete and confirm.
6. Stop the backend and reload: an error with **Try again** appears. Restart it and retry.
7. Narrow the window to 360 px: nothing scrolls sideways.
