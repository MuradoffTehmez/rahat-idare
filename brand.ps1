$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationCore, PresentationFramework, WindowsBase
$arm = 'M386,251 Q404,248 422,251 Q419,266 412,278 L406,272 Q410,265 412,258 Q404,257 396,258 C402,279 418,294 439.5,296.5 L439.5,305 C413,302 392,281 386,251 Z'
$word = 'M282,484 C254,458 206,477 206,515 C206,552 250,571 279,546 L272,537 C251,556 218,543 218,515 C218,487 250,474 275,493 Z M289,555 L326.5,471 L364,555 L351,555 L339,528 L314,528 L302,555 Z M318,517 L335,517 L326.5,498 Z M375,474 H386 V507 H422 V474 H434 V555 H422 V519 H386 V555 H375 Z M445,555 L482.5,471 L520,555 H507 L495,528 H470 L458,555 Z M474,517 H491 L482.5,498 Z M530,555 V470 L584,528 V474 H595 V559 L541,501 V555 Z M207,591 H341 V594 H207 Z M461,591 H595 V594 H461 Z'
$sub = 'M358,583 H361 V603 H358 Z M358,578 H361 V581 H358 Z M366,603 V582 L378,597 V583 H381 V604 L369,589 V603 Z M398,585 C393,580 385,582 385,588 C385,595 396,593 395,598 C394,601 389,601 386,598 L384,600 Q387,603 390,603 L389,606 H392 L393,603 Q398,602 398,597 C398,591 387,591 388,587 Q390,583 396,588 Z M400,603 L409,582 L418,603 H415 L412,596 H406 L403,603 Z M407,593 H411 L409,588 Z M419,603 L428,582 L437,603 H434 L431,596 H425 L422,603 Z M426,593 H430 L428,588 Z M435,583 H449 V586 H444 V603 H441 V586 H435 Z'
$paths = (0..7 | ForEach-Object { "<path transform='rotate($($_*45) 404 343.5)' fill='#cf1515' d='$arm'/>" }) -join ''
"<svg xmlns='http://www.w3.org/2000/svg' viewBox='194 237 413 382' fill-rule='evenodd'>$paths<path d='$word $sub'/></svg>" | Set-Content -Encoding ascii icons\cahan.svg
function Render-Brand([int]$width, [bool]$icon) {
    $v = [Windows.Media.DrawingVisual]::new(); $g = $v.RenderOpen()
    if ($icon) { $h = $width; $s = $width / 205; $x = 301.5; $y = 241 }else { $h = [int]($width * 382 / 413); $s = $width / 413; $x = 194; $y = 237 }
    $g.PushTransform([Windows.Media.MatrixTransform]::new($s, 0, 0, $s, (-$s * $x), (-$s * $y)))
    foreach ($i in 0..7) { $g.PushTransform([Windows.Media.RotateTransform]::new(($i * 45), 404, 343.5)); $g.DrawGeometry([Windows.Media.Brushes]::Transparent, $null, [Windows.Media.Geometry]::Parse($arm)); $g.DrawGeometry([Windows.Media.SolidColorBrush]::new([Windows.Media.Color]::FromRgb(207, 21, 21)), $null, [Windows.Media.Geometry]::Parse($arm)); $g.Pop() }
    if (!$icon) { $g.DrawGeometry([Windows.Media.Brushes]::Black, $null, [Windows.Media.Geometry]::Parse("$word $sub")) }
    $g.Pop(); $g.Close(); $rt = [Windows.Media.Imaging.RenderTargetBitmap]::new($width, $h, 96, 96, [Windows.Media.PixelFormats]::Pbgra32); $rt.Render($v)
    $enc = [Windows.Media.Imaging.PngBitmapEncoder]::new(); $enc.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($rt)); $ms = [IO.MemoryStream]::new(); $enc.Save($ms); return , $ms.ToArray()
}
[IO.File]::WriteAllBytes("$pwd\ui\brand.png", (Render-Brand 1239 $false))
[IO.File]::WriteAllBytes("$pwd\icons\mark.png", (Render-Brand 512 $true))
$sizes = 256, 128, 64, 48, 32, 24, 16; $icons = @(); foreach ($n in $sizes) { $icons += , (Render-Brand $n $true) }
$out = [IO.BinaryWriter]::new([IO.File]::Create("$pwd\icons\icon.ico")); $out.Write([int]65536); $out.Write([int16]$sizes.Count); $offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) { $out.Write([int](257 * ($sizes[$i] % 256))); $out.Write([int16]1); $out.Write([int16]32); $out.Write([int]$icons[$i].Length); $out.Write([int]$offset); $offset += $icons[$i].Length }
foreach ($b in $icons) { $out.Write([byte[]]$b) }; $out.Close()
