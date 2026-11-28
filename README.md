# Újezdská koruna

První krok aplikace: Vue frontend, Rust API a PostgreSQL. Aktuálně obsahuje účty, moderátorskou roli, správu akcí a týmové registrace, zásobník otázek a sestavování kvízů. Moderátorské ovládání večera přijde v dalším kroku.

## Místní spuštění

Vyžaduje Docker a Docker Compose.

```sh
cp .env.example .env
docker compose up --build
```

Otevřete http://localhost:8088. Databáze se vytvoří v Docker volume a migrace se spouští při startu API. Konfigurace Compose je určena pro lokální vývoj; před veřejným provozem vyžaduje další úpravy, zejména HTTPS a zabezpečení účtů.

Moderátora založíte ve dvou krocích: běžnou registrací a následným přidělením role z terminálu na serveru:

```sh
docker compose exec api koruna-api make-moderator clovek@example.cz
```

Role se načte při dalším načtení účtu. Běžná registrace nikdy nemůže přidělit moderátorská práva. Tento příkaz smí spouštět pouze správce prostředí.

## Vývoj mimo Docker

Backend vyžaduje PostgreSQL a proměnnou `DATABASE_URL`, pro místní HTTP dále `COOKIE_SECURE=false`. Spuštění: `cd backend && cargo run`. Frontend: `cd frontend && npm ci && npm run dev`; požadavky na `/api` se přesměrují na port 8080.

## Aktuální omezení

Obnova hesla, ověřování e-mailu, omezení pokusů o přihlášení a produkční nastavení nasazení nejsou zatím implementované. Nepoužívejte tuto první verzi pro veřejné účty bez jejich doplnění. Konfiguraci produkčního Traefiku a zálohování připravíme zvlášť podle aktuálního stavu domácího serveru.
