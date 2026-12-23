# Security

Only the newest version on the `main` branch gets fixes.

**Please do not describe a security problem in a public issue.** If the [Security tab](https://github.com/shin-valterra-frontend/GlossLens/security) shows "Report a vulnerability", use it. Otherwise open an issue that only says you found a security problem, without details, and a private channel will be arranged.

Good to know: the app runs without administrator rights and talks only to a translator on `127.0.0.1:11539`. The installer uses fixed versions of the models and of Ollama, and checks the SHA-256 of the Ollama download.
