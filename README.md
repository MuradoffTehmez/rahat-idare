# Rahat İdarə – Gənclər Şəhəri

**Windows üçün lokal mənzil, maliyyə və RFID kart reyestrinin idarəetmə proqramı.**

![Rust](https://img.shields.io/badge/Rust-D65A35?logo=rust&logoColor=white) ![Tauri](https://img.shields.io/badge/Tauri-24C8DB?logo=tauri&logoColor=white) ![PostgreSQL](https://img.shields.io/badge/PostgreSQL-4169E1?logo=postgresql&logoColor=white) ![Status](https://img.shields.io/badge/Versiya-1.7.0-blue)

**Müəllif:** Muradov Təhməz
**Vəziyyət:** Aktiv inkişaf və sınaq mərhələsi. Bu budaq 1.7.0 sınaq versiyası üçün hazırlanır; rəsmi yayımlanmış versiya [Releases](https://github.com/MuradoffTehmez/rahat-idare/releases) bölməsində göstərilir. İstehsalat üzrə qəbul ayrıca aparılır.

## Məqsəd

Mənzil və sakin məlumatlarını, xidmət haqlarını, fakturaları, ödənişləri, borcları və giriş kartlarının reyestrini vahid proqramda idarə etmək. Rust, Tauri və PostgreSQL əsasında yerli sınaq mühitində işləyir. SQLite yalnız əvvəlki versiyanın miqrasiyası və geri dönüşü üçün saxlanılır; mərkəzi API və şəbəkə üzrə istehsalat qəbulu ayrıca mərhələdir.

## İmkanlar

- Mənzil ID-si, ev kodu, blok, mərtəbə, sakin və hesab məlumatlarının uçotu.
- Xidmət tarifləri, aylıq fakturalar, qismən ödənişlər, borc və əməliyyat tarixçəsi.
- Excel idxalı və hesabat ixracı, PDF sənədləri ilə iş, audit.
- Bölmələrə ayrılmış, axtarışlı və ekran ölçüsünə uyğun Ayarlar mərkəzi; istifadəçi kartları və hesab statusları (aktiv, deaktiv, bloklanmış).
- Əməkdaş profili: ad, soyad, profil şəkli, vəzifə (administrator nəzarəti), yaradılma və son giriş tarixləri. Başlıqdakı istifadəçi adından Profilimə keçid.
- Administrator və əməkdaşların yaradılması, redaktəsi, parol sıfırlama, fərdi əməliyyat icazələri və Supervayzer, Mühasib, RFID operatoru, Auditor, Baxış istifadəçisi rol şablonları. Şablonlar seçilən icazələri göstərir; yalnız administrator saxladıqda tətbiq olunur. RFID qeydiyyatı administratora məxsusdur.
- Standart 24 saatlıq sürüşən fəaliyyətsizlik müddəti: real istifadə və yenidən açılış müddəti uzadır, fon yenilənməsi uzatmır. Administrator tərəfindən 1–168 saat seçimi və sessiyanın ləğvi; status/rol/şifrə dəyişikliyi əvvəlki sessiyanı etibarsız edir.
- Təhlükəsizlik və audit bölməsi: uğurlu/uğursuz girişlər, çıxış, sessiya bərpası və ləğvi, parol dəyişikliyi və icazə rəddi; təhlükəsizlik və uçot üzrə filter, son 24 saatın göstəriciləri. Şifrə və token jurnala yazılmır.
- PostgreSQL bazası, ehtiyat nüsxə və şifrəli məlumat paketi; əvvəlki arxivlər yalnız ayrıca miqrasiya aləti ilə oxunur.
- RFID kart reyestrinin Excel mənbəyindən yoxlanması və sinxronizasiyası.
- Açıq, tünd, Matrix və mavi mövzular; şrift ölçüsü və şüşə effekti. Cədvəl sıxlığı, zebra, standart sətir sayı və istifadəçiyə məxsus sütun seçimi.
- Cədvəllərdə kontekst menyusu: aç/redaktə et (icazəyə uyğun), xana/sətir kopyalama, bütün qeydlərdə axtarış, cari səhifədə filtr, sıralama, görünən sütunlar, yenilə və icazəli Excel ixracı. Ümumi proqram səthində Ctrl+A və sistemin standart sağ klik menyusu məhdudlaşdırılıb; mətn xanalarında normal davranış qorunur.
- Böyük maliyyə cədvəllərinin səhifələnməsi, optimallaşdırılmış borc hesablaması, rəngli maliyyə göstəriciləri və sabit başlıqla ayrıca sürüşən cədvəllər.
- Şirkət icmalı: kompleks / MTK, bina, blok və icazəli reyestr göstəriciləri; portal tarixçəsi ilə yerli maliyyə uçotu ayrı göstərilir.
- Ay sonu: seçilmiş dövrün fakturaları, aktiv ödənişləri, balans və ödəniş üsulları; Ayarların kateqoriya menyusu və sabit RFID qeydiyyat sahəsi.

Portal arxivi, ay sonu hesabatı, fiziki RFID inteqrasiyası və istehsalat qəbul sınaqları ayrıca davam edir. Mövcud funksiyalar yekun sınaqdan əvvəl canlı məlumatlarla istehsalatda istifadə edilməməlidir.

## BAS-IP və RFID inteqrasiyası

### V5 reyestrinin canlı izlənməsi (yalnız administrator)

RFID bölməsində **V5 Excel reyestrini seç** düyməsi ilə mövcud, təsdiqlənmiş yerli reyestri seçin. Rahat Bina və BAS-IP ilə işləyən mövcud V5 köməkçisi kartı oxuyur, qeydiyyatı təsdiqləyir və Excel-i saxlayır. Rahat İdarə administrator sessiyasında fayldakı dəyişiklikləri hər saniyə yoxlayır, yazılma başa çatdıqdan sonra UID, mənzil və giriş qruplarını yoxlayıb yalnız öz PostgreSQL reyestrinə sinxronlaşdırır. Orijinal Excel-ə yazmır, cihazlara giriş icazəsi vermir və hesab parollarını saxlamır. Operator və nəzarətçi bu sinxronizasiyanı başlada və ya idarə edə bilməz.

Həmçinin **Yerli jurnal oxunuşu** vasitəsilə administrator oxuyucunun TSV jurnalını seçə və yeni UID-ləri qəbul reyestrinə avtomatik yaza bilər. Qəbul reyestri kartlara mənzil və ya giriş icazəsi təyin etmir. Canlı cihaz və V5 köməkçisinin bağlantısı fiziki şəbəkədə ayrıca sınaqdan keçirilməlidir.


### Avadanlıq və tətbiq sahəsi

Rahat İdarə layihəsinin RFID istiqaməti BAS-IP markalı və uyğun inteqrasiya imkanlarına malik digər istehsalçıların RFID kart oxuyucuları, girişə nəzarət panelləri və identifikasiya avadanlıqları ilə iş proseslərinin avtomatlaşdırılmasına yönəlib. Konkret cihaz modelindən asılı olmayan yanaşma nəzərdə tutulur. Faktiki uyğunluq cihazın proqram təminatı, kart standartı, identifikator formatı və məlumatların əldə edilməsi üsulu üzrə ayrıca yoxlanılmalıdır. Praktiki sınaqlar BAS-IP avadanlığı ilə aparılıb.

### Texniki problem və format seçimi

13,56 MHz RFID kartlarının qeydiyyatı zamanı müxtəlif fiziki kartların BAS-IP sistemində eyni identifikatorla görünməsi müşahidə edilib. Müstəqil oxuyucu və NFC ilə müqayisə zamanı fərqli identifikatorlar müşahidə olunub. Bu nəticə kartların eyni və ya saxta olduğunu sübut etmir; identifikatorun oxunuş və çevrilmə formatlarının uyğunluğu araşdırılmalıdır.

| Məlumat formatı | Praktiki sınaq nəticəsi |
| --- | --- |
| Wiegand 26-bit | Fərqli kartların bəzi identifikatorları eyni görünürdü. |
| Wiegand 34-bit | Sınaq zamanı təkrarlanma problemi tam aradan qalxmadı. |
| Wiegand 58-bit | Geniş formatda sınaq kartlarının fərqli identifikatorları ayrıldı; reyestr üçün bu format seçildi. |

Wiegand RFID kart növü deyil, oxuyucu ilə idarəetmə avadanlığı arasında identifikator məlumatının ötürülməsi formatıdır. Uzun identifikatorun daha qısa formata çevrilməsi zamanı məlumatın bir hissəsinin itməsi və eyni nəticənin alınması mümkündür; bu, müşahidə olunan problemin mümkün izahıdır, istehsalçının daxili çevrilmə alqoritmi barədə təsdiqlənmiş iddia deyil. Wiegand 58 seçimi bütün kart və cihazlar üçün universal uyğunluq və ya kriptoqrafik təhlükəsizlik zəmanəti vermir.

### Wiegand bitlərinin hesablanması və identifikatorun maksimum uzunluğu

13,56 MHz kartın radio tezliyidir (13 560 000 Hz); identifikatorun bit və ya rəqəm sayını təyin etmir. Məsələn, MIFARE ailəsində 4 bayt (32 bit) və 7 bayt (56 bit) identifikatorlu variantlar mövcuddur. 1 bayt = 8 bit.

Wiegand-ın burada nəzərdən keçirilən iki paritet bitli formatlarında:

- Məlumat bitləri: n = çərçivənin ümumi bit sayı − 2.
- Nəzəri qiymət sayı: 2ⁿ (sıfır daxil olmaqla).
- İşarəsiz maksimum onluq qiymət: 2ⁿ − 1.
- Maksimum onluq rəqəm sayı: floor(log₁₀(2ⁿ − 1)) + 1.

| Wiegand formatı | Paritet bitləri | Məlumat bitləri | Məlumat həcmi | Nəzəri maksimum (DEC) | Maks. onluq rəqəm | Maksimum (HEX) | Maks. HEX uzunluğu |
| --- | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| 26-bit | 2 | 24 | 3 bayt | 16 777 215 | 8 | `FFFFFF` | 6 |
| 34-bit | 2 | 32 | 4 bayt | 4 294 967 295 | 10 | `FFFFFFFF` | 8 |
| 58-bit | 2 | 56 | 7 bayt | 72 057 594 037 927 935 | 17 | `FFFFFFFFFFFFFF` | 14 |

HEX onaltılıq say sistemidir (0–9 və A–F); bir HEX simvolu 4 biti, iki HEX simvolu bir baytı ifadə edir. Məsələn, 24 bit = 6 HEX simvolu, 32 bit = 8 HEX simvolu, 56 bit = 14 HEX simvolu. Maksimumlar hər məlumat bitinin 1 olması ilə alınır. Başlanğıc sıfırlar identifikatorun sabit uzunluğunu qorumaq üçün saxlanılır.

Məsələn, Wiegand 58-də iki paritet biti çıxıldıqda 56 məlumat biti qalır: 58 − 2 = 56; 56 ÷ 8 = 7 bayt; 2⁵⁶ − 1 = 72 057 594 037 927 935 (17 onluq rəqəm). 7 baytlıq identifikator 14 HEX simvolu ilə ifadə edilə bilər.

Paritet daxil olmaqla bütün çərçivə nəzəri işarəsiz ədəd kimi götürülərsə, yuxarı hədd 26 bit üçün 67 108 863 (8 rəqəm), 34 bit üçün 17 179 869 183 (11 rəqəm), 58 bit üçün 288 230 376 151 711 743 (18 rəqəm) olar. Bunlar identifikatorun maksimumu deyil: paritet bitləri məlumatın bir hissəsi sayılmır və bütün çərçivə kombinasiyaları etibarlı olmur.

Yuxarıdakı hesablamalar bütün məlumat bitləri birlikdə işarəsiz ədəd kimi qəbul edildikdə doğrudur. Faktiki cihaz çıxışı obyekt kodu (facility code), kart nömrəsi, bayt ardıcıllığı, paritet və istehsalçının konfiqurasiyasından asılı ola bilər. Tam 7 baytlıq məlumatı 24 və ya 32 bitə itkisiz yerləşdirmək ümumi halda mümkün deyil; eyni qısa nəticəyə çevrilən fərqli identifikatorlar yarana bilər. Buna görə reyestrdə tam identifikatoru mətn kimi saxlamaq, əvvəldəki sıfırları qorumaq və uzun rəqəmləri Excel-də ədəd formasına çevirməmək vacibdir.

Əlavə texniki istinadlar: [BAS-IP Wiegand formatları](https://bas-ip.com/articles/wiegand-protocol-in-access-control/), [NXP MIFARE UID emalı](https://www.nxp.com/docs/en/application-note/AN10927.pdf), [NXP 13,56 MHz MIFARE texniki sənədi](https://www.nxp.com/docs/en/data-sheet/MF1S50YYX_V1.pdf).


### Avtomatlaşdırma prinsipi

1. RFID kart oxuyucusundan identifikator alınır.
2. İdentifikator tam uzunluğu qorunmaqla saxlanılır; təkrar və uyğunsuz qeydlər yoxlanılır.
3. Kart uyğun mənzil ID-si və ev kodu ilə əlaqələndirilir; təyin ediləcək giriş icazələri yoxlanılır.
4. Səlahiyyətli operator əməliyyatı təsdiqləyir.
5. Təsdiqlənmiş qeyd reyestrə sinxronlaşdırılır və əməliyyatın nəticəsi izlənilir.

Bu yanaşma əl ilə məlumat daxil edilməsini, təkrar identifikator riskini və mənzilə yanlış kart təyin olunması ehtimalını azaltmağa xidmət edir. Bu repozitoriyadakı lokal proqram uyğun Excel reyestrinin oxunması, məlumatların yoxlanması və lokal bazaya sinxronizasiyası üzrə mənbə kodunu ehtiva edir. Canlı portalda kart yaratmaq və fiziki oxuyucudan birbaşa avtomatik qeydiyyat ayrıca inteqrasiya mərhələsidir; hazırkı mənbə buraxılışı bu imkanların bütün avadanlıqlarda işlədiyinə zəmanət vermir.

Texniki istinad: [BAS-IP rəsmi Wiegand məlumatı](https://bas-ip.com/?p=74487). Yalnız idarə etmək səlahiyyətiniz olan giriş sistemlərində və kartlarla işləyin.


## Yükləmə və işə salma

[Rəsmi buraxılışlar](https://github.com/MuradoffTehmez/rahat-idare/releases) bölməsindən mənbə kodunu əldə edə bilərsiniz. Hazırda ictimai quraşdırıcı və real məlumat paketi təqdim edilmir.

Windows 11 x64 üçün mənbədən yığmaq:

- Rust stable və `x86_64-pc-windows-gnu` hədəfi, LLVM-MinGW UCRT x64 və WebView2 Runtime.
- Layihənin yerli yığım skripti `build-local.ps1` ayrıca `cargo`, `rust`, `llvm`, `gcc` qovluqları və quraşdırıcı mərhələsi üçün rəsmi Microsoft WebView2 paketi tələb edir. Bu alətlər repozitoriyaya daxil edilmir.
- Alətlər və linker düzgün sazlandıqdan sonra layihənin kökündə:

```powershell
cargo fetch --locked --target x86_64-pc-windows-gnu
cargo test --locked --offline --release
cargo build --locked --offline --release
```

Çıxış proqramı: `target/release/gencler.exe`. Quraşdırıcı yığımı ayrıca WebView2Loader.dll və Microsoft Evergreen offline paketini tələb edir; `package.ps1` və `build-local.ps1` fayllarına baxın. Təmiz Windows kompüterində son quraşdırma sınağı hələ tamamlanmayıb. `--isolated-test` ilə ayrı sınaq profilində yoxlama aparmaq mümkündür.

## Versiya tarixçəsi və yol xəritəsi

Ətraflı dəyişikliklər: [CHANGELOG.md](CHANGELOG.md). Ayarlar mərhələləri ayrı PR və yoxlamalarla buraxılır: 1.3.0 – dizayn və əməkdaş profili; 1.3.1 – icazələr, rol şablonları, sessiya və cədvəl görünüşü; 1.3.2 – təhlükəsizlik və audit; 1.3.3 – baza və ehtiyat nüsxə; 1.3.4 – məlumat keyfiyyəti; 1.3.5 – RFID və inteqrasiya; 1.3.6 – sistem və dəstək. 1.3.4–1.3.6 eyni 1.3.6 buraxılışında toplanıb; fiziki cihazların canlı qəbulu ayrıca aparılır.

## Proqram haqqında

Ayarlar menyusunda ayrıca Proqram haqqında səhifəsi: faktiki versiya, proqram fayllarının ölçüsü, quraşdırma məlumatları, müəllif, texniki dəstək və rəsmi GitHub keçidləri.

## Əməkdaş qeydiyyatı (1.5.0)

Giriş ekranında Daxil ol, Qeydiyyat və Aktivləşdir ayrıdır. Qeydiyyat yalnız yerli müraciət yaradır; administrator Ayarlar → İstifadəçilər → Qeydiyyat müraciətləri bölməsində müraciəti yoxlayır, rol və icazələri seçir və birdəfəlik 15 dəqiqəlik səkkizrəqəmli kod yaradır. Əməkdaş qeydiyyat zamanı şifrəsini seçir; ayrıca aktivləşdirmədə yalnız kodu daxil edir. Şəbəkə serveri və vahid mərkəzi baza ayrıca mərhələdir; bu sınaq versiyasında şəbəkə sorğusu göndərilmir.

## İstifadə qaydası

1. İlk açılışda ilk administrator hesabını özünüz yaradın. Sınaq üçün ayrıca `--isolated-test` profilindən istifadə edin. Ayarlar → İstifadəçilər vasitəsilə əməkdaş yaradın, rol şablonunu və icazələri nəzərdən keçirib təsdiqləyin. Profilim bölməsində öz ad, soyad və şəklinizi idarə edin.
2. Mənzil reyestrini uyğun Excel sütunları ilə idxal edin. Ev kodu ilə mənzil ID-sini qarışdırmayın. Kart reyestri üçün uyğun mənbə faylını seçin.
3. Xidmət tariflərini və fakturaları düzgün dövr üzrə yoxlayın. Ödəniş üçün unikal qəbz/istinad, məbləğ və tarix daxil edin; ləğv və düzəliş tarixçəsini qoruyun.
4. Borc, ay sonu və hesabat bölmələrindən istifadə edin. İxracdan əvvəl nəticələri mənbə sənədləri ilə tutuşdurun.
5. Ehtiyat nüsxəni etibarlı yerdə saxlayın. Bərpadan əvvəl cari bazanı ayrıca qoruyun.

Şəxsi məlumat, sakin giriş kodu, kart identifikatoru, Excel/PDF arxivi və işçi məlumat bazası GitHub-a daxil edilməməlidir. Proqramdaxili səlahiyyətlər Windows fayl icazələrini əvəz etmir; lokal bazanın özü şifrələnmir. Şifrəli paket ayrıca qorunan köçürmə üçündür.

## İştirak və qaydalar

- [Təklif və dəyişiklik qaydaları](CONTRIBUTING.md)
- [Təhlükəsizlik qaydaları](SECURITY.md)
- [Davranış qaydaları](CODE_OF_CONDUCT.md)
- [Lisenziya](LICENSE)
- [Sınaq qeydləri və yoxlama qaydaları](TESTS.md)
- [Versiya tarixçəsi](CHANGELOG.md)
- [Mənbə kodunun məxfiliyi](scripts/PUBLIC_SOURCE.md)

Mənbə kodu görünəndir (source-available). Proqramı işlətmək, kodu öyrənmək və müəllifə pull request göndərmək olar. Kodun başqa layihədə istifadəsi, satışı və müstəqil yayılması müəllifin yazılı icazəsi olmadan qadağandır. Bu, MIT və ya başqa açıq mənbə lisenziyası deyil. Rəsmi versiyalar yalnız bu repozitoriyada dərc olunur.

## Müəllif və texniki dəstək

- Müəllif və texniki əlaqələndirici: **Muradov Təhməz**.
- Naşir: **Cahan İnşaat MMC**.
- Cahan İnşaat çağrı nömrəsi: **\*8575**.
- İnşaat ofisi / WhatsApp: **+994 10 398 00 00**.
- Rəsmi sayt: [cahaninsaat.az](https://cahaninsaat.az/).
- Texniki müraciətlər: [GitHub Issues](https://github.com/MuradoffTehmez/rahat-idare/issues).
- Sənədləşdirmə: [GitHub Wiki](https://github.com/MuradoffTehmez/rahat-idare/wiki).

© 2026 Muradov Təhməz.


## Korporativ giriş və qeydiyyat (1.5.0)

- Tünd göy brend sahəsi, aydın giriş və qeydiyyat seçimləri, vahid menyu və panel üslubu. Əvvəlki açıq, tünd, Matrix və mavi mövzular qorunur.
- Administrator Ayarlar → İstifadəçilər və rollar → Qeydiyyat müraciətləri bölməsində müraciəti təsdiqləyir, rol və icazələri seçir. Əməkdaş qeydiyyatda şifrəsini seçir və ayrıca Aktivləşdir panelində yalnız kodu daxil edir. Özbaşına administrator hesabı yaradılmır.
