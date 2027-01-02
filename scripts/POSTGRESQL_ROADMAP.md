# Rahat İdarə — PostgreSQL və çoxkompleksli sistem

## Mövcud vəziyyət və keçid sərhədi

1.5.0 (PR #34) yerli SQLite, Rust/Tauri və JavaScript əsasında işləyir. Bu buraxılışın məlumat bazası, girişləri, sənədləri, mövcud EXE və Setup-u ilkin mərhələdə dəyişdirilmir. İş eyni layihə/budaq üzərində geri dönə bilən hissələrlə aparılır. 5 yanvar rəhbərlik təsdiqindən əvvəl şirkət serveri, şəbəkə xidmətləri və istehsalat miqrasiyası işə salınmır.

## Hədəf arxitektura

- Rahat İdarə masaüstü tətbiqi → qorunan mərkəzi API → PostgreSQL.
- Müştəri kompüterləri PostgreSQL portuna birbaşa qoşulmur; tətbiq hesablarının yoxlanması, sessiyalar, rol və obyekt icazələri API səviyyəsində tətbiq edilir.
- Hər müştəri/holdinq ilkin mərhələdə ayrıca baza və ayrıca quraşdırma ilə ayrılır. Eyni holdinq daxilində təşkilat, MTK, kompleks, bina, blok, mərtəbə və əmlak səviyyələri sərbəst müəyyən edilir. Bütün bağlı cədvəllərdə müvafiq identifikator və foreign key qaydaları tətbiq edilir.
- Təşkilat daxilində rəhbərlik yalnız öz obyektlərini müqayisə edə bilər. Başqa şirkətin məlumatları, audit, sənədlər və ixraclar heç bir halda açılmır.
- PostgreSQL əsas, yeganə həqiqət mənbəyidir; SQLite yalnız əvvəlki versiyanın təhlükəsiz miqrasiyası üçün oxunaq rejimində saxlanır. İstehsalat üçün iki aktiv baza və səssiz SQLite fallback yoxdur.
- Hesablar, Argon2 hash-ləri, rollar, sessiya qeydləri, əmlak, sakin, tarif, faktura, ödəniş, kart, cihaz, məxfi sənəd, audit, qeydiyyat və bərpa məlumatları PostgreSQL-də saxlanılır. Sənədlər və kodlar serverdə qorunan açarla şifrələnir. Köhnə DPAPI məzmununun deşifrə edilməsi yalnız orijinal səlahiyyətli Windows mühitində aparılır; açıq mətn diskə, loqa və GitHub-a yazılmır.
- Ayrı migration owner və məhdud hüquqlu runtime DB rolu, parametrli SQL, təşkilat üzrə sorğu məhdudiyyəti və lazım olduqda RLS; superuser/BYPASSRLS rolundan runtime üçün istifadə edilmir.
- Məxfi bağlantı parametrləri versiya nəzarətinə daxil edilmir. Serverin lokal bağlantısı default olaraq loopback; şirkət şəbəkəsinə yalnız təsdiqlənmiş TLS/API bağlantısı açılır.

## Setup — quraşdırma rejimləri

1. **Lokal idarəetmə / Server:** PostgreSQL quraşdırılmasını, dəstəklənən versiyanı, xidmətin mövcudluğunu, uyğun portu və hazır bağlantını yoxlayır. Mövcud PostgreSQL işləkdirsə təkrar quraşdırmır, mövcud instansa toxunmadan xüsusi Rahat İdarə bazası və minimal səlahiyyətli rol seçilir. Quraşdırılıb, amma xidmət cavab vermirsə yenidən quraşdırmaq əvəzinə xidmət/port konfiqurasiyası yoxlanılır.
2. **İşçi kompüteri:** PostgreSQL serveri quraşdırılmır. Təsdiqli mərkəzi API ünvanı, TLS və giriş yoxlanılır.
3. **Yeni PostgreSQL lazımdırsa:** rəsmi Windows paketinin doğrulanmış versiyası, imzası və hash-i yoxlanır; administratorın təsdiqi ilə ayrıca xidmət/port və məlumat qovluğu seçilir. Mövcud server, data directory, port və autentifikasiya qaydaları üzərinə yazılmır. DB parolu istifadəçi tərəfindən daxil edilir və qorunan yaddaşda saxlanılır.
4. PostgreSQL və şəbəkə hazır olmadan server rejimində uğur göstərilmir. Uğursuzluq halında geri çəkilmə və yenidən cəhd imkanı; məlumatlar silinmir.
5. Silmə proqramı tətbiqə məxsus komponentləri ayırır. Paylaşılan PostgreSQL instansı və başqa bazalar heç vaxt avtomatik silinmir. Rahat İdarə məlumat bazasının tam silinməsi ayrıca açıq təsdiq tələb edir.

## Miqrasiya

- Mövcud SQLite sxeminin bütün cədvəllərini xəritələndir: users, rights, units, snapshot, documents, cards, rfid_intake, mirror, codes, services, bills, payments, parts, audit, enrollment, staff və backup cədvəlləri.
- İdxal başlamazdan əvvəl yoxlanmış ehtiyat nüsxə al; PostgreSQL sınaq bazasına atomik köçürülmə. Birinci təşkilat və kompleks Gənclər şəhəri, mövcud identifikatorlar və maliyyə/kart tarixçəsi qorunur.
- Pul məbləğləri qəpiklə tam ədəd, real date/timestamptz, unikal kompleksdaxili kodlar və stable ID; ödəniş təkrarı üçün idempotency və tranzaksiya.
- Cədvəl sətrinin sayı, xarici açarlar, kart UID-ləri, faktura/ödəniş/borc cəmi, sənəd bütövlüyü, login və səlahiyyətlər uyğunluq hesabatında təsdiqlənir.
- PostgreSQL backup/restore sınağı, iki istifadəçi eyni anda yazma, bağlantı kəsilməsi, başqa təşkilatın sorğu/ixrac cəhdi və bütün əvvəlki regressiya sınaqları keçmədən yeni bazaya keçid edilmir.

## İnkişaf ardıcıllığı

- 1.6.0: universal əmlak modeli + PostgreSQL quruluşu və sınaq mühiti, köhnə bazanın itkisiz miqrasiyası; quraşdırıcıda preflight.
- 1.7.0: qorunan mərkəzi API, server/client quraşdırma, şəbəkə sınağı, obyekt üzrə real səlahiyyətlər, mərkəzi audit/backup.
- 1.8.0: analitika, texniki xidmət, əlavə avadanlıq inteqrasiyaları.
- 2.0.0: müstəqil müştəri quraşdırmaları, kommersiya lisenziyası, yeniləmə və dəstək; hüquqi/lisenziya yoxlaması və pilot təsdiqi.

## Rəsmi texniki istinadlar

- https://www.postgresql.org/download/windows/
- https://www.postgresql.org/docs/18/app-pg-isready.html
- https://www.postgresql.org/docs/18/ddl-rowsecurity.html
- https://www.postgresql.org/docs/18/app-pgdump.html
- https://www.postgresql.org/docs/18/app-pgrestore.html

Bu sənəd hədəf dizaynıdır; mövcud 1.5.0-da PostgreSQL inteqrasiyasının hazır olduğunu göstərmir.

### Migration helper - current implementation boundary
Schema versions 1-4 and the separately gated PostgreSQL helper support verified, encrypted legacy staging, normalized property hierarchies, resident and administrator cards, staff/request history, archived snapshots, documents, initial codes and audit. Original blank or duplicate display codes remain distinguishable by stable property IDs and addresses. Stored encrypted rows and re-encrypted documents are verified against the source. Historical portal invoices and payments remain in the imported snapshot; they are not mistaken for the local operational ledger. Migration deliberately rejects an unexpected nonempty legacy operational table until it has an explicit mapping.

### PostgreSQL-only backend implementation

The installed local PostgreSQL desktop path already handles existing operational actions. The 1.7.0 frontend stage is separate from backend changes. The next development branch makes PostgreSQL mandatory for the desktop and installer: no SQLite IPC dispatch, no automatic fallback, no parallel writes. SQLite remains only in the opt-in migration helper and historical isolated tests; the verified legacy backup stays offline until cutover acceptance. Run the migration helper explicitly with `cargo run --locked --features postgres,legacy-migration --bin rahat-postgres-check -- ...`.

Backend acceptance is staged, not inferred from UI previews:
1. Enforce a PostgreSQL-only desktop dependency graph and setup; fail closed if the server, schema, tenant binding or account is unavailable. Maintain a verified rollback backup without enabling dual writes.
2. Implement tenant-scoped organization/MTK, complex, building, block, floor and unit creation/edit/list operations with stable IDs, validation and audit; retain existing identifiers and scope each export.
3. Persist company branding and optional employee assignment fields. Profile fields do not grant authorization. Persist scoped notifications/read state and keep account switching password-authenticated.
4. Implement tariff models, comparative reports, expense planning, equipment and access policies, maintenance and staff role templates; verify cross-complex access and monetary invariants.
5. Implement server/client separation, restricted API and database roles, transport security, backup/restore verification, and licensing with explicit provisioning. Do not expose a local database port or assume production network approval.
6. Connect each approved visual form to its authorized operation and build/install from the same tested source; test empty, populated, reconnect, unauthorized and conflicting-write cases in disposable PostgreSQL fixtures before updating the real database.

No customer data, database credentials, migration keys, backup files or setup binaries may be committed.


### Third stage: universal building and property registry (user-approved scope)

- Multiple organizations/MTKs and complexes inside one authorized tenant; independent names, codes, addresses and construction/sales/operation statuses. Cross-complex comparisons only within authorized scope.
- Buildings and entrances/blocks have stable IDs and freely chosen codes/names (A/B/C, 1/2/3 or other); entrance number and address, lifts, access devices and zones are independent records. Building/block counts derive from actual records, not hard-coded assumptions.
- Every floor has its own level, label, type (basement/parking/technical/residential/commercial/mixed) and independently registered unit count. A floor may contain apartments, offices, shops, storage, parking, technical and other units. Never force all blocks/floors to share one layout.
- Each unit has an independent stable ID, unique scope-aware code, number, type, area in m², rooms, lifecycle status. Ownership and occupancy are people-to-unit relationships with start/end dates; multiple simultaneous residents, family members and owners are supported. Do not replace old occupancy history when editing current assignments.
- Configurable code-generation template, communal/service categories and effective-date tariffs; financial invariants, RFID/card categories, lift and zone assignments, employee roles and object-level permissions. All inputs are plain data through parameterized PostgreSQL commands.
- A create/edit/list workflow is considered finished only when PostgreSQL persistence, readback, isolation, audit, backups, and the installed screen are verified. New customer configuration does not modify the existing migrated customer records unless explicitly selected and saved.
