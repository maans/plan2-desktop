# Plan 2.0 Desktop – GitHub-bygning

Denne mappe er roden af et selvstændigt GitHub-repository til Plan 2.0 Desktop.
Upload **indholdet af mappen** til repositoryets rod. Bevar mapperne `app`, `src-tauri` og `.github`.

## Manuel testbygning

1. Åbn repositoryet på GitHub.
2. Vælg fanen **Actions**.
3. Vælg workflowet **Build Plan 2.0**.
4. Klik **Run workflow** → **Run workflow**.
5. Vent, til kørslen er færdig.
6. Åbn kørslen. Tauri-opgaverne bygger macOS, Windows og Linux.

Workflowet opretter som udgangspunkt en kladdeudgivelse (Draft release). Åbn fanen
**Releases**, kontrollér filerne, og offentliggør kladden, når den er klar.

## Ny version

Opdatér versionsnummeret ens i:

- `package.json`
- `src-tauri/tauri.conf.json`
- `src-tauri/Cargo.toml`

Commit ændringen og kør workflowet igen.

## Struktur

- `app/` – selve Plan 2.0-webappen
- `src-tauri/` – desktopskallen og filassociationen `.plan2`
- `.github/workflows/build-plan2.yml` – GitHubs programbygger
- `package.json` – Tauri CLI og buildkommandoer
