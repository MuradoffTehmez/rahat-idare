# Sınaq və qəbul qaydaları

## Cari inkişaf — 1.7.0
- Bütün JavaScript sınaqları, o cümlədən header/auth, hesaba keçid, profilin könüllü sahələri, lokal kontekst, cədvəl görünüşü və təhlükəsiz bildirişlər yoxlanır.
- Sintetik brauzer sınağı: Hesab dəyiş və Hesab əlavə et ekranlarında Geri qayıt cari sessiyanı qoruyur; təsdiqlənmiş keçid login ekranına aparır, əvvəlki hesabın seçilməsi şifrəni tələb edir.
- 11 bölmə üzrə dörd tema və 130% miqyasda toolbar xətləri, bildiriş/PDF idarələri, reyestr rəngləri, Ay sonu seçimlərinin daşmaması və Ayarlar yoxlanıb.
- Şüşə saydamlığının 0–35% sərhədləri, aktiv/söndürülmüş vəziyyət, dəyərin yadda saxlanması və dörd temada 130% miqyasda başlıq/PDF idarələri yoxlanıb.
- Çapda seçilmiş kompleks/bina/blok və hesabat başlığı qorunur. Yeni modul backend-ləri önizləmə mərhələsindədir.

## Əvvəlki 1.6.0 qəbul qaydaları
- Rust: `cargo test --locked --offline --release` (17 avtomatik sınaq). Əsas ssenari: hesab yaratma, bloklama, parol sıfırlama, profil qorunması, sürüşən sessiya müddəti, fon sorğusunun müddəti uzatmaması və ləğv, təhlükəsizlik auditi, icazəsiz əməliyyatın rəddi, uçot, Excel/PDF, bərpa.
- JavaScript: `node ui/controls.test.js`, `node ui/table-menu.test.js`, `node ui/about.test.js`. Yeni: node ui/reporting.test.js — kompleks/blok qruplaşdırması, tarix sərhədləri, ləğv edilmiş ödənişlər, təhlükəsiz mətn, Ayarlar kateqoriyaları və RFID sürüşmə qaydaları. Sintetik 4 801 faktura üçün borc hesablamasının uyğunluğu, cədvəl davranışı, profil, rol şablonları və görünüş ayarları yoxlanır.
- Sınaq üçün real sakin, kart, Excel/PDF, şifrə və maliyyə məlumatlarını repozitoriyaya daxil etməyin.

- 1.6.0 vizual qəbul: beş JavaScript test skripti keçdi (about, auth, controls, reporting, table-menu). Sintetik brauzer sınaqlarında dörd tema, 130% miqyas, adi istifadəçi menyusu, giriş/qeydiyyat/aktivləşdirmə/bərpa, kompleks seçimi, 16 önizləmə modulu, canlı brend adı və sağ klik davranışı yoxlandı.
- PostgreSQL rejimli release EXE və sınaq Setup yığımı, paketdən bağlantı yoxlaması, quraşdırılmış EXE-nin SHA-256 eyniliyi və canlı İcmal/Komplekslər/sağ klik menyusu təsdiqləndi. Yeni modulların qalıcı konfiqurasiya backend-i, təmiz maşında PostgreSQL təminatı və geniş şəbəkə qəbulu növbəti mərhələdir.
- Vizual qəbul meyarları: [CONTRIBUTING.md](CONTRIBUTING.md).

## Quraşdırıcı
`build-local.ps1` Rust testlərini, release EXE-ni və quraşdırıcı paketini hazırlayır. Setup smoke sınağı, SHA-256 uyğunluğu və məhsul versiyası yoxlanmalıdır. Quraşdırıcı imzasız ola bilər; Microsoft runtime və loader imzaları ayrıca yoxlanır.

## Canlı qəbul siyahısı
- Təmiz Windows/WebView2 mühiti, mövcud versiyadan yenilənmə, quraşdırma və silmə.
- Giriş, sessiyanın yenidən açılması, hesab statusları, profil şəkli və administrator/əməkdaş səlahiyyətləri.
- Bütün mövzular, ekran ölçüləri, cədvəl sürüşdürməsi, axtarış, sütunlar və maliyyə nəticələri.
- Excel ixracı, arxiv bərpası, hesabatlar, RFID cihaz/V5 inteqrasiyası və şəbəkəsiz iş.
- Canlı qəbul nəticələri avtomatik testlərdən ayrıdır; yoxlanmayan hissə buraxılış qeydində göstərilməlidir.

## Tarix
0.1.0 (30.12.2026) ilkin sintetik inteqrasiya sınaqları və Setup smoke yoxlamaları aparılmışdı. Sonrakı mənbə dəyişikliyi və yoxlamalar PR-larda, versiya tarixçəsi [CHANGELOG.md](CHANGELOG.md)-də saxlanılır.


- Dəvət: düzgün kod, təkrar istifadə, müddəti bitmiş və ləğv edilmiş kod, yanlış istifadəçi adı, administrator rolunun qadağan edilməsi, icazə və köhnə baza uyğunluğu.
- Giriş: ilk administrator, standart giriş, dəvətlə qeydiyyat, şifrəni göstər/gizlət, istifadəçi adının könüllü yadda saxlanması, mövzu və pəncərə ölçüsü.

- Qeydiyyat müraciəti olmadan kod yaradılması, təkrar müraciət, təsdiqsiz giriş və təkrar aktivləşdirmə rədd edilir; qeydiyyat və aktivləşdirmə formaları ayrıdır.

- Tam IPC zərfində qeydiyyat, təsdiqsiz girişin rəddi, kodla aktivləşdirmə, təkrar və ləğv edilmiş kod, beş uğursuz cəhdin bloklanması, bərpa müraciəti; səkkiz xana və yadda saxla sınaqları.
