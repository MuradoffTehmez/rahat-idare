# İctimai mənbə kodunun qorunması

- Pull request-lər Windows Rust və JavaScript sınaqları, yalnız mənbə kodu üzrə məxfilik yoxlaması (public source guard) və CodeQL yoxlamalarından keçir. Asılılıq yeniləmələri ayrıca PR-larda aparılır.
- Göndərmədən əvvəl yerli pre-push qoruyucusu işlədilməlidir; GitHub-da sonradan yoxlama məlumatın əvvəlki ifşasını geri qaytarmır.
- Bloklanmış yoxlamanı keçməyə çalışmayın. Mənbəni yerli mühitdə yoxlayın, real məlumatı sintetik nümunə və ya yerli konfiqurasiya ilə dəyişin. İfşa olunmuş giriş məlumatlarını yeniləyin.
- Avtomatik qaydalar bütün məxfi məlumatları aşkarlamır. Şübhəli nəticələr nəzarətlə yoxlanmalıdır.
- Real Excel/PDF, yerli baza, giriş reyestrləri, əməkdaş profil şəkilləri, sessiya faylları, parollar və yığım nəticələri ictimai repozitoriyadan kənarda saxlanır. Yalnız rəsmi dəstək üçün təsdiqlənmiş əlaqə məlumatları yayımlana bilər.
- Sınaq və sənədləşdirmə üçün sintetik nümunələr istifadə edin.
