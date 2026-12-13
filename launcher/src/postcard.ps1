$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Drawing
$src=[System.Drawing.Image]::FromFile($env:CTA_IMG); $b=New-Object System.Drawing.Bitmap($src); $src.Dispose()
$g=[System.Drawing.Graphics]::FromImage($b); $g.SmoothingMode='AntiAlias'; $g.TextRenderingHint='AntiAliasGridFit'; $g.InterpolationMode='HighQualityBicubic'
try {
  $s=$b.Height/1440.0; $w=[single](860*$s); $h=[single](250*$s); $m=[single](56*$s)
  $g.TranslateTransform($m, $b.Height-$m-$h); $g.RotateTransform(-2.5)
  $round={ param($x,$y,$cw,$ch,$r) $p=New-Object System.Drawing.Drawing2D.GraphicsPath; $d=2*$r
    $p.AddArc($x,$y,$d,$d,180,90); $p.AddArc($x+$cw-$d,$y,$d,$d,270,90); $p.AddArc($x+$cw-$d,$y+$ch-$d,$d,$d,0,90); $p.AddArc($x,$y+$ch-$d,$d,$d,90,90); $p.CloseFigure(); $p }
  foreach($i in 1..6){ $sh=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(22,0,0,0)); $o=[single]($i*2.2*$s); $p=& $round ($o*0.4) $o $w $h (10*$s); $g.FillPath($sh,$p); $sh.Dispose(); $p.Dispose() }
  $paper=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255,246,240,226)); $p=& $round 0 0 $w $h (10*$s); $g.FillPath($paper,$p); $p.Dispose()
  $ink=[System.Drawing.Color]::FromArgb(255,44,36,58); $soft=[System.Drawing.Color]::FromArgb(255,128,116,140); $line=New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(70,44,36,58),[single](1.5*$s))
  $ps=[single](190*$s); $px=[single](30*$s); $py=[single](30*$s)
  $frame=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::White); $g.FillRectangle($frame,$px-6*$s,$py-6*$s,$ps+12*$s,$ps+12*$s)
  if($env:CTA_PIC -and (Test-Path -LiteralPath $env:CTA_PIC)){ $pic=[System.Drawing.Image]::FromFile($env:CTA_PIC); $g.DrawImage($pic,$px,$py,$ps,$ps); $pic.Dispose() }
  else { $dark=New-Object System.Drawing.SolidBrush($ink); $g.FillRectangle($dark,$px,$py,$ps,$ps); $gold=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255,244,196,84))
    $pts=@(); foreach($i in 0..9){ $r=if($i%2){$ps*0.17}else{$ps*0.4}; $a=[math]::PI*($i/5.0)-[math]::PI/2; $pts+=New-Object System.Drawing.PointF(($px+$ps/2+$r*[math]::Cos($a)),($py+$ps/2+$r*[math]::Sin($a))) }; $g.FillPolygon($gold,$pts) }
  $dash=New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(255,246,240,226),[single](3*$s)); $dash.DashStyle='Dot'; $g.DrawRectangle($dash,$px-6*$s,$py-6*$s,$ps+12*$s,$ps+12*$s)
  $tx=[single]($px+$ps+34*$s); $tw=[single]($w-$tx-30*$s)
  $fh=New-Object System.Drawing.Font('Segoe UI',[single](19*$s),[System.Drawing.FontStyle]::Regular,[System.Drawing.GraphicsUnit]::Pixel)
  $bs=New-Object System.Drawing.SolidBrush($soft); $bi=New-Object System.Drawing.SolidBrush($ink)
  $g.DrawString($env:CTA_HEAD,$fh,$bs,$tx,[single](34*$s))
  $size=44.0; do { $ft=New-Object System.Drawing.Font('Segoe UI Semibold',[single]($size*$s),[System.Drawing.FontStyle]::Bold,[System.Drawing.GraphicsUnit]::Pixel); $fit=$g.MeasureString($env:CTA_TITLE,$ft).Width -le $tw; if(-not $fit){ $ft.Dispose(); $size-=2 } } until($fit -or $size -lt 20)
  if(-not $fit){ $ft=New-Object System.Drawing.Font('Segoe UI Semibold',[single](20*$s),[System.Drawing.FontStyle]::Bold,[System.Drawing.GraphicsUnit]::Pixel) }
  $fmt=New-Object System.Drawing.StringFormat; $fmt.Trimming='EllipsisCharacter'; $fmt.FormatFlags='NoWrap'
  $g.DrawString($env:CTA_TITLE,$ft,$bi,(New-Object System.Drawing.RectangleF($tx,[single](66*$s),$tw,[single](64*$s))),$fmt)
  $g.DrawLine($line,$tx,[single](140*$s),$tx+$tw,[single](140*$s)); $g.DrawLine($line,$tx,[single](196*$s),$tx+$tw,[single](196*$s))
  $fw=New-Object System.Drawing.Font('Segoe UI',[single](26*$s),[System.Drawing.FontStyle]::Regular,[System.Drawing.GraphicsUnit]::Pixel)
  $g.DrawString($env:CTA_WHEN,$fw,$bi,$tx,[single](152*$s))
  $g.DrawString('Claude Theft Auto',$fh,$bs,$tx,[single](204*$s))
  $g.ResetTransform()
  $c=[System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object { $_.MimeType -eq 'image/jpeg' } | Select-Object -First 1
  $q=[System.Drawing.Imaging.EncoderParameters]::new(1); $q.Param[0]=[System.Drawing.Imaging.EncoderParameter]::new([System.Drawing.Imaging.Encoder]::Quality,[long]92)
  $b.Save($env:CTA_TO,$c,$q)
} finally { $g.Dispose(); $b.Dispose() }
