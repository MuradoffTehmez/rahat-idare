# Təhlükəsizlik qaydaları

## Dəstəklənən versiyalar

1.7.0 cari inkişaf versiyasıdır; 1.4.0 sınaq buraxılışı yayımlanıb. Yeni hesabatlar yalnız mövcud icazəli məlumatlardan istifadə edir və dinamik mətnlər HTML kimi şərh edilmir. Yayımlanmış buraxılışları [GitHub Releases](https://github.com/MuradoffTehmez/rahat-idare/releases) bölməsindən yoxlayın. İstehsalat üzrə qəbul və dəstək statusu ayrıca təsdiqlənir. Təhlükəsizlik düzəlişləri ayrıca PR vasitəsilə nəzərdən keçirilir.

## Təhlükəsizlik boşluğunun bildirilməsi

Həssas boşluğu açıq GitHub Issue və ya Pull Request-də paylaşmayın. GitHub repozitoriyasında Private vulnerability reporting mövcuddursa, Security bölməsindən şəxsi hesabat göndərin. Əks halda [müəllifin GitHub profili](https://github.com/MuradoffTehmez) üzərindən məxfi əlaqə kanalı istəyin.

Hesabatda versiya/commit, təsirlənən funksiya, təkrarlama addımları, təsir, mümkün həll və yalnız sintetik sınaq məlumatı olsun. Real sakin məlumatı, giriş kodu, RFID identifikatoru, şifrə, daxili IP, PDF və maliyyə sənədləri göndərməyin.

## Yoxlama sərhədləri

- Yalnız özünüzə aid və ya yazılı icazə verilmiş təcrid olunmuş sınaq mühitindən istifadə edin.
- Giriş və səlahiyyət yoxlaması, məlumat bazası bütövlüyü, idxal/ixrac, şifrəli paket, fayl yolları və şəxsi məlumatların sızması əsas diqqət sahələridir.
- Canlı binaların giriş sistemlərini, üçüncü tərəf portallarını, real kartları və istifadəçiləri icazəsiz sınaqdan keçirməyin və xidmətə mane olmayın.
- Boşluğun açıqlanmasını müəlliflə əlaqələndirin; düzəliş yoxlanana qədər istismar detallarını ictimailəşdirməyin.

## Hesablar və sessiyalar

- Şifrələr Argon2 ilə heşlənir; administrator parolu sıfırlaya bilər, mövcud şifrəni oxuya bilməz. Hesablar aktiv, deaktiv və bloklanmış ola bilər; yalnız aktiv hesab daxil ola bilər.
- Administrator sistem əməliyyatlarını idarə edir. Əməkdaşın fərdi icazələri hər əməliyyatda server qatında yenidən yoxlanır; rol şablonları yalnız administratorun təsdiqlədiyi icazələrdir. Son administratorun hesabı qorunur. RFID qeydiyyat və mənbə dəyişiklikləri administratora məxsusdur.
- Standart sürüşən fəaliyyətsizlik müddəti 24 saatdır; real istifadə və etibarlı yenidən açılış müddəti uzadır, fon sorğuları uzatmır; administrator yerli hesab üzrə 1, 8, 12, 24, 48, 72 və ya 168 saat təyin edə bilər. Şifrə, rol, status, icazə və sessiya müddəti dəyişdikdə əvvəlki sessiya reviziya ilə etibarsız edilir. Yadda qalan sessiyanın tokeni Windows DPAPI ilə qorunur. Uzun sessiya paylaşılan kompüterdə tövsiyə edilmir.
- Profil redaktəsi istifadəçi adını, rolunu və səlahiyyətini dəyişmir. Şəkil yerli bazada saxlanılan məhdud ölçülü JPEG-dir. Vəzifəni administrator dəyişə bilər.
- Windows sistem administratoru lokal fayllara giriş əldə edə bilər; tətbiqdəki rol Windows giriş hüquqlarının əvəzi deyil.

## İstifadəçi məlumatlarının qorunması

Lokal bazanın özü diskdə şifrələnmir; Windows giriş hüquqları, etibarlı ehtiyat nüsxə və disk təhlükəsizliyi vacibdir. PDF-lər, giriş məlumatları, kart reyestrləri və real Excel sənədləri ictimai repozitoriyaya yüklənməməlidir. İlkin sakin giriş kodu yalnız səlahiyyətli istifadəçiyə göstərilməlidir. Şübhəli arxiv və Excel fayllarını idxal etməyin. Köhnə SQLite arxivindən uçot bərpasında cari əməkdaş hesabları, profil və sessiya siyasəti əvəzlənmir; digər sxem fərqləri rədd edilir. Şifrəli məlumat paketi yalnız uyğun boş təyinat bazasında qəbul olunur.


## Dəvətlə əməkdaş qeydiyyatı

- Dəvət yalnız aktiv administrator tərəfindən yaradılır; 15 dəqiqəlik səkkizrəqəmli təsadüfi kod yalnız bir dəfə göstərilir. Bazada yalnız Windows DPAPI ilə qorunan açarla hesablanan iz saxlanılır. İstifadəçi adı, rol və icazələr dəvətə bağlanır. Administrator rolu bu axınla verilmir; qeydiyyat sessiya və icazə yaratmadan əvvəl dəvəti atomik istehlak edir. Kod audit jurnalına yazılmır.


### Qeydiyyatın təsdiqi (1.5.0)
- Qeydiyyat müraciəti hesab və giriş hüququ yaratmır. Administrator təsdiqi və məhdud müddətli, bir dəfə istifadə olunan kod olmadan aktivləşdirmə mümkün deyil. Kodun Windows DPAPI ilə qorunan açarla hesablanan izi saxlanılır; rol və icazələr yalnız administrator tərəfindən seçilir. Müraciətlər bu versiyada yerli bazadadır.

- Təhlükəsizlik auditinin və ümumi auditin baxış və ixracı yalnız administratora aiddir; əvvəlki audit icazələri adi istifadəçidə bu hüququ açmır.
