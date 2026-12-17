
using namespace System.Drawing
Add-Type -AssemblyName System.Drawing
$icons = @{}
$sizes = 16,20,24,32,40,48,64,96,128,256
foreach($n in $sizes){
 $img=[Bitmap]::new($n,$n)
 $g=[Graphics]::FromImage($img)
 $g.SmoothingMode='AntiAlias'
 $g.PixelOffsetMode='Half'
 $g.ScaleTransform(($n/256),($n/256))
 $tile=[Drawing2D.GraphicsPath]::new()
 foreach($arc in @(@(4,4,180),@(144,4,270),@(144,144,0),@(4,144,90))){
  $tile.AddArc($arc[0],$arc[1],108,108,$arc[2],90)
 }
 $tile.CloseFigure()
 $g.FillPath([Drawing2D.LinearGradientBrush]::new([Point]::new(0,0),[Point]::new(210,256),[Color]::FromArgb(31,65,88),[Color]::FromArgb(7,15,37)),$tile)
 $g.DrawPath([Pen]::new([Color]::FromArgb(65,128,151),4),$tile)
 $pen=[Pen]::new([Color]::FromArgb(86,245,207),22)
 $pen.StartCap=$pen.EndCap='Round'
 $g.TranslateTransform(128,128)
 for($i=0;$i -lt 4;$i++){
  $path=[Drawing2D.GraphicsPath]::new()
  $path.AddLine(-77,-34,-77,-53)
  $path.AddArc(-77,-77,48,48,180,90)
  $path.AddLine(-53,-77,-34,-77)
  $g.DrawPath($pen,$path)
  $g.RotateTransform(90)
 }
 $g.FillEllipse([SolidBrush]::new([Color]::FromArgb(255,83,100)),-43,-43,86,86)
 $buf=[IO.MemoryStream]::new()
 $img.Save($buf,[Imaging.ImageFormat]::Png)
 $icons[$n]=$buf.ToArray()
 $g.Dispose();$img.Dispose()
}
[IO.File]::WriteAllBytes("$PSScriptRoot\assets\frameharbor.png",$icons[256])
$out=[IO.BinaryWriter]::new([IO.File]::Create("$PSScriptRoot\assets\frameharbor.ico"))
$out.Write([uint16]0);$out.Write([uint16]1);$out.Write([uint16]$sizes.Count)
$offset=6+16*$sizes.Count
foreach($n in $sizes){
 $out.Write([byte]($n%256));$out.Write([byte]($n%256));$out.Write([uint16]0)
 $out.Write([uint16]1);$out.Write([uint16]32)
 $out.Write([int]$icons[$n].Length);$out.Write([int]$offset)
 $offset+=$icons[$n].Length
}
foreach($n in $sizes){$out.Write($icons[$n])}
$out.Dispose()
