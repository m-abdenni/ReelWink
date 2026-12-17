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
 $mint=[SolidBrush]::new([Color]::FromArgb(80,246,208))
 $navy=[SolidBrush]::new([Color]::FromArgb(10,27,48))
 $body=[Drawing2D.GraphicsPath]::new()
 foreach($arc in @(@(23,58,180),@(118,58,270),@(118,138,0),@(23,138,90))){
  $body.AddArc($arc[0],$arc[1],60,60,$arc[2],90)
 }
 $body.CloseFigure()
 $g.FillPath($mint,$body)
 $g.FillPolygon($mint,[Point[]]@([Point]::new(190,110),[Point]::new(230,82),[Point]::new(230,174),[Point]::new(190,146)))
 $g.FillEllipse($navy,40,94,66,66)
 $g.FillEllipse([SolidBrush]::new([Color]::FromArgb(255,77,101)),52,106,42,42)
 if($n -gt 32){$g.FillEllipse([Brushes]::White,60,112,11,11)}
 $wink=[Pen]::new($navy.Color,13)
 $wink.StartCap=$wink.EndCap='Round'
 $g.DrawBezier($wink,120,130,128,113,145,113,153,130)
 $g.DrawBezier($wink,83,165,96,177,112,177,125,165)
 $wink.Dispose();$mint.Dispose();$navy.Dispose();$body.Dispose()
 $buf=[IO.MemoryStream]::new()
 $img.Save($buf,[Imaging.ImageFormat]::Png)
 $icons[$n]=$buf.ToArray()
 $g.Dispose();$img.Dispose()
}
[IO.File]::WriteAllBytes("$PSScriptRoot\assets\reelwink.png",$icons[256])
$out=[IO.BinaryWriter]::new([IO.File]::Create("$PSScriptRoot\assets\reelwink.ico"))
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
