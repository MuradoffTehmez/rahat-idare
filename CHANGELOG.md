# Dəyişiklik tarixçəsi

Bu sənəd mənbə kodunun versiyalarını göstərir. Rəsmi buraxılışın vəziyyətini [GitHub Releases](https://github.com/MuradoffTehmez/rahat-idare/releases) bölməsindən yoxlayın.

## 1.7.0 — vizual inkişaf və sınaq
- Vahid başlıq və altlıq, sessiya bildirişləri, profil menyusu, könüllü istifadəçi adı yaddaşı və hesab seçimi; geri qayıtma cari sessiyanı qoruyur, hesab keçidi yenidən giriş tələb edir.
- Bölməli profil ekranı; əlavə iş yeri, kompleks və bina sahələri məcburi deyil və önizləmədir.
- Kompleks, bina və blok üzrə əlaqəli filtrlər, çap/PDF-də seçilmiş kontekst və başlıq qorunur; yığcam cədvəl axtarışı, seçilən sütunlar, sabit başlıqlar.
- Ayarlarda sadələşdirilmiş keçidlər, vahid görünüş, bildiriş kateqoriyaları, oxunaqlı qrafik şkalaları və Setup/silmə mərhələ göstəriciləri.
- Daimi semantik sol xətlər, sarı bildiriş paneli və ikonlu PDF/Çap; Ay sonu alətlərinin səliqəli qruplaşdırılması, boş əməliyyat vəziyyəti və ekran ölçüsünə uyğunlaşma.
- Bütün bölmələrdə semantik düymə hover və seçilmiş kateqoriya rəngləri, vahid yüngül fon vurğusu.
- Şüşə effekti üçün 0–35% saydamlıq sürgüsü, dəyərin yadda saxlanması və oxunaqlı sabit başlıq.
- Yeni modul backend-ləri hələ qoşulmayıb. Bu, yerli PostgreSQL sınaq versiyasıdır; rəsmi buraxılış deyil.

## 1.6.0 — inkişaf və sınaq
- PostgreSQL keçidi, təşkilatlararası məlumat ayrılığı, məhdud tətbiq hesabı və sınaq quraşdırıcısının vahid sistem/bağlantı yoxlaması (PR #35).
- Yeni korporativ interfeys istiqaməti: qruplaşdırılmış ikonlu naviqasiya, kontekst başlığı, balanslı göstəricilər və real məlumatlardan trend qrafiki.
- Giriş və qeydiyyat ekranları, Setup və silmə paneli üçün vahid vizual üslub. Rəsmi buraxılış yalnız qəbul sınaqlarından və rəhbərlik təsdiqindən sonra.


- İcmalda təşkilat üzrə ümumi və ayrıca kompleks baxışı; faktiki reyestr, məna daşıyan rəngli kart kənarları, real məlumat qrafikləri və aydın boşluqlar.
- Komplekslər reyestri, bina/blok strukturu və 16 vizual idarəetmə modulu; üfüqi kateqoriyalar, şirkət/proqram adı və loqonun canlı önizləməsi. Yeni konfiqurasiya formaları hələ backend-ə yazılmır.
- Bütün modullarda, RFID qeydiyyatında və Ayarlarda vahid rəng və komponent qaydası; kontekstə uyğun sağ klik menyusu (yenilə, kopyala, şrift ölçüsü, menyu və tam ekran). [Dizayn standartı](CONTRIBUTING.md).

## 1.5.0 — sınaq inkişafı
- Tam ekran mərkəzləşməsi, rəngli giriş sekmələri, loqo məsafəsi və tək şifrə gözü; qeydiyyat üçün ata adı və şifrə, aktivləşdirmə üçün səkkiz rəqəm xanası, yerli şifrə bərpası müraciəti.
- Qeydiyyat müraciəti, administrator təsdiqi və hesabın aktivləşdirilməsi ayrılıb; şəbəkə serveri bu sınaq versiyasına daxil deyil.

- Premium korporativ giriş və qeydiyyat; vahid tünd göy brend sahəsi, menyu, başlıq və kartlar. Digər mövzular saxlanılır.
- Administrator tərəfindən birdəfəlik 15 dəqiqəlik kod kodu, əvvəlcədən verilmiş rol və icazələr, dəvətləri idarə etmə və ləğv etmə. Şifrə və kod audit jurnalında saxlanılmır.

## 1.4.0 — sınaq buraxılışı yayımlandı (PR #33)

- Silmə paneli: Setup ilə eyni korporativ görünüş, faktiki versiya, mərhələlər və məlumatları qoruyan / tam silmə seçimlərinin aydın ayrılması.

- Ay sonu: 200 sətirlik səhifələmə, dövr xülasəsinin təkrar hesablanmaması, gecikdirilmiş axtarış və yalnız cədvəlin yenilənməsi; bütün dövr hesablamaları və ixrac qorunur.

- Setup pəncərəsində quraşdırıcının faktiki məhsul versiyası sol marka panelində proqram adının altında bir dəfə göstərilir; korporativ brend kompozisiyası və üç mərhələli quraşdırma statusu.

- Şirkət icmalı: yerli reyestr və maliyyə göstəriciləri, kompleks / bina / blok üzrə qruplaşdırma, ayrıca portal tarixçəsi.
- Ay sonu: dövr üzrə açılış və bağlanış borcu, fakturalar, aktiv ödənişlər və ödəniş üsulları; arxiv xülasəsi ayrıca.
- Sistem menyusu: Ayarlar və Proqram haqqında; təhlükəsizlik, ehtiyat nüsxə, məlumat keyfiyyəti, RFID və dəstək Ayarların daxili kateqoriyalarından açılır.
- RFID qeydiyyatında sabit başlıq, daxili sürüşdürmə və yenilənmədə scroll mövqeyinin qorunması.

## 1.3.6 — yayımlandı (1.3.4–1.3.6 birləşdirilib)

- Məlumat keyfiyyəti: natamam mənzil sahələri, təkrar kodlar, RFID əlaqələri və maliyyə tutuşdurması; axtarışlı tapıntılar, yalnız oxuma və aid bölməyə keçid.
- RFID və inteqrasiya: seçilmiş Excel faylının real vəziyyəti, yerli jurnal və qəbul göstəriciləri; mövcud sinxronizasiya, qeydiyyat və infrastruktur keçidləri. Fiziki cihaz bağlantısı ayrıca təsdiqlənməlidir.
- Sistem və dəstək: proqram, SQLite, baza bütövlüyü, arxiv ölçüləri/vaxtları və şəxsi məlumat olmayan diaqnostika hesabatı; GitHub Releases, Wiki və Issues.

## 1.3.3 — hazırlanır

- Yerli baza və ehtiyat nüsxə idarəetmə mərkəzi; arxivlərin tarixi, ölçüsü və bütövlük yoxlaması.
- Administrator tərəfindən 24/72/168 saatlıq avtomatik nüsxə seçimi; standart olaraq söndürülüb. Bərpa əvvəlcə cari bazanın ehtiyat nüsxəsini yaradır, hesablar və audit qorunur.

## 1.3.2 — hazırlanır
- Sürüşən fəaliyyətsizlik müddəti, real istifadədən sonra yenilənmə; fon sorğuları müddəti uzatmır.
- Uğurlu və uğursuz giriş, çıxış, sessiya bərpası/bitməsi, şifrə dəyişikliyi və icazə rəddi auditdə görünür.
- Təhlükəsizlik xülasəsi və audit kateqoriyası filtri, köhnə sessiyanın şifrə dəyişikliyində etibarsız edilməsi.

## 1.3.1 — PR #29
- Fərdi əməliyyat icazələrinin qruplaşdırılması; Supervayzer, Mühasib, RFID operatoru, Auditor və Baxış istifadəçisi şablonları; administratorun təsdiqi tələb olunur.
- Əməkdaşın ad-soyad və vəzifəsinin administrator tərəfindən redaktəsi; yeni hesab yaradılarkən profil məlumatları və icazələr.
- Hesab üzrə 1–168 saatlıq sessiya müddəti seçimi, sessiyanın ləğvi və icazə düzəlişindən sonra köhnə sessiyanın etibarsız edilməsi.
- Cədvəl sıxlığı, zebra, standart sətir sayı, istifadəçi üzrə yadda qalan görünən sütunlar və görünüşün sıfırlanması.
- Ayarlar kartlarında uyğunlaşan düzülüş, sənədləşdirmənin yenilənməsi.

## 1.3.0 — PR #28
- Axtarışlı, kateqoriyalara ayrılmış Ayarlar mərkəzi; administrator və əməkdaş idarəsi.
- Profilim: ad, soyad, vəzifə, şəkil, giriş və yaradılma tarixləri; başlıqdan birbaşa keçid.
- Aktiv, deaktiv, bloklanmış hesablar; özbaşına rol yüksəldilməsinin qarşısı.
- Azərbaycan dilində şəkil seçimi, səliqəli profil forması, köhnə SQLite arxivləri ilə bərpa uyğunluğu.

## 1.2.2 — PR #27
- Xidmət, faktura, ödəniş və borc ekranlarında optimallaşdırılmış hesablamalar və səhifələnmə.
- Rəngli maliyyə göstəriciləri; bütün cədvəl bölmələrində tam ekran hündürlüyündən istifadə və sabit idarəetmə hissəsi.

## 1.2.1 — PR #26
- Görünən sütunlar panelinin dizaynı, X düyməsi və gizli sütunlardan yaranan boşluğun aradan qaldırılması.
- Bütün qeydlərdə düzgün axtarış, uzun dəyərlərin kopyalanması; sürüşdürmə sərhədləri.

## 1.2.0 — PR #25
- Ümumi cədvəl kontekst menyusu, yeniləmə, sütun idarəsi, kopyalama, filtr, sıralama və səlahiyyətli ixrac.

## 1.1.1 — PR #24
- Proqram haqqında kartlarının düzülüşü; Ctrl+A, sağ klik və bütün səhifə seçiminin məhdudlaşdırılması.

## 1.1.0 — PR #23
- Proqram haqqında səhifəsi, real versiya, ölçü, naşir və dəstək məlumatları.

## 1.0.1 — PR #22
- Windows quraşdırma metadatası: məhsul adı, versiya, naşir, müəllif, açıqlama, ölçü və dəstək.

## 1.0.0
- Windows desktop proqramı, lokal uçot, RFID reyestri və ilkin Setup.
