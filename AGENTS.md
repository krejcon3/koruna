# Újezdská koruna – pravidla projektu

- Frontend stavět ve Vue jako jednu aplikaci se skutečným klientským routováním. Nevytvářet pro jednotlivé stránky samostatné HTML aplikace.
- Backend připravovat v Rustu jako samostatné API pro web i budoucí mobilní aplikaci; perzistence v relační SQL databázi (preferovaně PostgreSQL).
- Zachovat schválený vizuální směr: jemný krémový podklad, primární modrá, doplňková oranžová. Stávající HTML/CSS je pouze vizuální prototyp.
- Stavět komponentní systém. Před implementací zkontrolovat existující komponenty a styly a upřednostnit jejich opětovné použití. Sdílené prvky a designové tokeny spravovat centrálně; vyhýbat se kopírování stylů mezi stránkami.
- Sdílené komponenty upravovat s ohledem na všechna místa použití, ověřovat i responzivitu a přístupnost.
- Pracovat po odsouhlasených krocích: po vizuálním návrhu účty a role, potom akce a registrace týmů, otázky a kvízy, nakonec prostředí moderátora.
- Při návrhu produkčního nasazení respektovat konvence domácího serveru zaznamenané v Knowledge Hubu; před nasazením ověřit aktuální stav.
- Authentik pro tuto aplikaci nepoužívat; slouží pro administraci domácího serveru. Přihlašování uživatelů aplikace řešit samostatně.
- Pro ikony používat Lucide jako hlavní sadu. Importovat jen potřebné ikony, držet jednotné velikosti a tloušťku čáry; ikonová tlačítka musí mít přístupný název.
