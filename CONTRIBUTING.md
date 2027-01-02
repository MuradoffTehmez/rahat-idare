# Layihəyə töhfə

Rahat İdarə üçün təkliflər, səhv bildirişləri və pull request-lər qəbul edilir. Rəsmi dəyişikliklər yalnız müəllifin nəzərdən keçirməsindən sonra birləşdirilir.

## Təklif

1. Mövcud Issues bölməsinə baxın.
2. Yeni issue açarkən məqsədi, gözlənilən nəticəni və konkret problemi izah edin.
3. Ekran görüntüsü göndərirsinizsə, real məlumatları gizlədin. Təhlükəsizlik məsələləri üçün [SECURITY.md](SECURITY.md) qaydalarını izləyin.

## Pull request

1. [Lisenziyanı](LICENSE) oxuyun, rəsmi repozitoriyanı GitHub-da fork edin.
2. Dəyişiklik üçün ayrıca budaq yaradın.
3. Kiçik və izahlı commit-lər hazırlayın. Rust, JavaScript, CSS və verilənlər bazası dəyişikliklərində mövcud üslubu qoruyun.
4. Uyğun sınaqları çalışdırın; hansı sınaqların keçdiyini və hansının edilmədiyini yazın.
5. Pull request-də dəyişiklik, səbəb, yoxlama nəticəsi və mümkün təsiri qeyd edin; uyğun etiketləri və icraçını seçin. Birbaşa main-ə göndərməyin.
6. Yeni funksiya və baza sxemi dəyişəndə README, SECURITY (lazım gəldikdə), TESTS və CHANGELOG-u uyğunlaşdırın; əvvəlki baza/arxiv uyğunluğunu sintetik sınaqla yoxlayın.
7. Windows Rust və JavaScript testləri, public source guard və CodeQL yoxlamaları uğurla bitmədən birləşdirməyin. Review qeydlərinə düzəliş commit-i və test nəticəsi ilə cavab verin.

Parol, API açarı, real Excel və PDF, məlumat bazası, kart identifikatoru, şəxsi məlumat, quraşdırıcı və yığım nəticələrini commit etməyin. Sınaq üçün sintetik məlumatdan istifadə edin. Asılılıq və lisenziya dəyişikliklərini ayrıca qeyd edin. Töhfə göndərməklə [LICENSE](LICENSE) sənədindəki töhfə şərtlərini qəbul edirsiniz.

Fork yalnız öyrənmə, sınaq və rəsmi layihəyə təklif məqsədi daşıyır; ayrıca məhsul və ya icazəsiz buraxılış üçün deyil. Müəllif pull request-i qəbul edə, düzəliş istəyə və ya rədd edə bilər.


## Vahid vizual dizayn standartı

Bütün ekranlarda eyni korporativ vizual dil tətbiq edilir. İstifadəçi bir bölmədən digərinə keçəndə fərqli məhsul görməməli, göz yorğunluğu yaranmamalıdır.

- **Əhatə:** giriş, qeydiyyat, aktivləşdirmə, şifrə bərpası, İcmal, komplekslər, əmlak və sakinlər, RFID kart qeydiyyatı və reyestri, infrastruktur, maliyyə, hesabat, audit, ayarlar, dəstək, Setup və silmə pəncərəsi.
- **Kartlar və düymələr:** eyni sərhəd, radius, boşluq, şrift, ölçü və fokus qaydası; kartların sol kənarında nazik semantik rəng xətti. Təkrarlanan UI elementləri ortaq komponent və stil qaydalarından istifadə etməlidir.
- **Rənglər:** mavi — məlumat və faktura; yaşıl — ödəniş və uğurlu əməliyyat; qırmızı — borc, ləğv və bloklanma; narıncı — xəbərdarlıq; firuzəyi — cihaz və RFID; bənövşəyi — hesab və istifadəçi. Rəng yeganə məlumat göstəricisi deyil; aydın mətn və ikon da olmalıdır.
- **İkonlar:** konkret bölməni və əməliyyatı ifadə etməlidir; təsadüfi və təkrar işarələrdən uzaq dur. Eyni xətt çəkisi və vizual ölçü istifadə et.
- **İcmal:** şirkət üzrə ümumi və ayrı kompleks üzrə baxışlar, mənbəyə uyğun real göstəricilər, balanslı qrafiklər. Boş və ya uydurma qrafiklə ekranı doldurma.
- **Komplekslər:** real təşkilat/kompleks/bina/blok iyerarxiyası, aydın reyestr və forma axını; backend qoşulmayıbsa önizləmə kimi dürüst göstər. Başqa təşkilatın məlumatı görünməməlidir.
- **Miqyas və tema:** açıq, tünd, mavi və Matrix mövzularında eyni yerləşmə; pəncərə ölçüsünə və 90–130% şriftə uyğunlaşma. Sahələr üst-üstə düşməməli, mətn daşmamalı, lazımsız böyük boşluq və sıxlıq olmamalıdır.
- **Qəbul sınağı:** real proqramın ekranlarını admin və adi istifadəçi rollarında yoxla; təhlükəsiz sintetik məlumatla ölçü, tema, rəng, kart, forma, cədvəl, menyu və Setup sınaqları apar. Backend, icazə və məlumatlara vizual düzəliş adı ilə toxunma.
- **Buraxılış:** görüntünü faktiki yoxlamadan və yekun paketi təsdiqləmədən hazır elan etmə.

- **Müştəri brendi:** administrator şirkət adı, proqramın görünən adı, kompleks adı və loqonu konfiqurasiya etməli; giriş, əsas menyu və Setup üçün eyni kimlik önizlənməlidir. Qalıcı dəyişikliklər təşkilat üzrə səlahiyyətli PostgreSQL konfiqurasiyasında saxlanmalıdır; müştərilər arasında qarışmamalıdır. Məhsulun hüquqi adı və müəlliflik məlumatı ayrıca qorunmalıdır.

- **Kontekst menyusu:** sağ klik yalnız cədvəllərlə məhdud deyil. Digər bölmələrdə kontekstə uyğun yenilə, mətn kopyala, menyunu yığ/genişləndir, şrift ölçüsü və tam ekran seçimləri təqdim olunur. Redaktə sahələrinin standart mətn əməliyyatları və məxfi sahələrin qorunması saxlanmalıdır.

- **Yuxarı panel və profil:** bildiriş və profil menyusu bütün bölmələrdə sabit komponentdir. Hesab dəyişərkən cari sessiya bitir, növbəti giriş şifrə tələb edir; yalnız könüllü yadda saxlanmış istifadəçi adları seçilə bilər. İş yeri, departament, kompleks və bina sahələri könüllü önizləmədir, backend qoşulana qədər profil məlumatına yazılmır. Görünüş seçimləri və sıfırlama məlumat bazasını dəyişməməlidir.

- **Sadə naviqasiya:** əsas bölmələr üçün yan menyu əsas keçid yeridir. Ayarlar kartları yalnız aidiyyəti iş axınını açır; alt ekranlarda bir qayıtma keçidi kifayətdir. Audit, RFID, İcmal və dəstək ekranlarında təkrar ümumi keçidlər deyil, kontekstə uyğun funksional əməliyyatlar saxlanılır.
- Şüşə görünüşü seçilən saydamlıq səviyyəsi ilə yüngül səthlərdə tətbiq olunur (0–35%, ilkin 12%). Yapışqan başlıq, əsas naviqasiya, PDF/Çap və profil idarələri örtülü və oxunaqlı qalmalıdır; daxili compositor blur tətbiq edilmir. Şüşə söndürüləndə sürgü passivdir, dəyər lokal saxlanılır və görünüş sıfırlananda ilkin səviyyəyə qayıdır.
- Düymələrin üzərinə gəldikdə bütün sistemdə funksiyanın semantik rəngindən 15% səth vurğusu istifadə olunur; aktiv seçim daha aydın, sidebar isə öz tünd səthi ilə uyğun işarələnir. Mətn və ikon temanın oxunaqlı rəngində qalır.
