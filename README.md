# Újezdská koruna

Aplikace pro kvízové večery: Vue frontend, Rust API a PostgreSQL. Obsahuje účty, správu akcí a týmových registrací, zásobník otázek, sestavování kvízů, moderování s projekcí a vyhlášení výsledků.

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

## Průběh kvízu

Moderátor přiřadí kvíz k akci a otevře moderátorský pohled. Zahájení přepne kvíz do spuštěného stavu; po poslední položce jej moderátor ručně ukončí. Poté lze zadat body, vyhlásit výsledky a v detailu akci uzavřít a zveřejnit. Uzavřením se uloží veřejná kopie kvízu a správných odpovědí.

Projekce se otevírá v samostatném okně stejného prohlížeče a synchronizuje se přes jeho místní úložiště. Pro projektor je tedy potřeba použít druhou obrazovku připojenou ke stejnému počítači.

## Aktuální omezení

Obnova hesla, ověřování e-mailu, omezení pokusů o přihlášení a produkční nastavení nasazení nejsou zatím implementované. Nepoužívejte tuto první verzi pro veřejné účty bez jejich doplnění. Konfiguraci produkčního Traefiku a zálohování připravíme zvlášť podle aktuálního stavu domácího serveru.
