param([Parameter(Mandatory)][string]$FFmpegRoot)
$ErrorActionPreference='Stop'
$ff=Join-Path $FFmpegRoot 'bin\ffmpeg.exe'
$probe=Join-Path $FFmpegRoot 'bin\ffprobe.exe'
$dir=New-Item -ItemType Directory -Force "$PSScriptRoot\target\smoke"
function Invoke-Encoder {
 & $ff -loglevel error -y @args
 if ($LASTEXITCODE) {throw 'FFmpeg test failed'}
}
Push-Location $dir
try {
 Invoke-Encoder -filter_complex 'testsrc2=size=1280x720:duration=2:rate=30,fps=30,split=2[main][small];[main]scale=1280:720:force_original_aspect_ratio=decrease:force_divisible_by=2,pad=1280:720:(ow-iw)/2:(oh-ih)/2,setsar=1,format=yuv420p[v];[small]fps=6,scale=640:360:force_original_aspect_ratio=decrease,pad=640:360:(ow-iw)/2:(oh-ih)/2,format=rgb24[p]' -map '[v]' '-c:v' libx264 -preset veryfast -crf 22 test.mkv -map '[p]' '-c:v' rawvideo -threads 1 -f rawvideo preview.raw
 if ((Get-Item preview.raw).Length -ne 8294400) {throw 'Incorrect preview size'}
 Invoke-Encoder -f lavfi -i 'sine=frequency=440:duration=1' -ar 48000 -ac 2 -f s16le desktop.pcm
 Invoke-Encoder -f lavfi -i 'sine=frequency=660:duration=2' -ar 44100 -ac 1 -f s16le mic.pcm
 Invoke-Encoder -i test.mkv -f s16le -ar 48000 -ac 2 -i desktop.pcm -f s16le -ar 44100 -ac 1 -i mic.pcm -filter_complex '[1:a]volume=1,aresample=48000[a1];[2:a]volume=0.5,aresample=48000[a2];[a1][a2]amix=inputs=2:normalize=0,alimiter=limit=0.95,apad[mix]' -map '[mix]' '-c:a' aac '-b:a' 192k -ac 2 -shortest -map '0:v' '-c:v' copy -movflags +faststart test.mp4
 $media=& $probe -v error -show_streams -show_format -of json test.mp4 | ConvertFrom-Json
 if ($media.streams.codec_name -notcontains 'h264' -or $media.streams.codec_name -notcontains 'aac' -or [Math]::Abs([double]$media.format.duration - 2) -gt 0.1) {throw 'Invalid media'}
 $media.streams | Select-Object codec_name,width,height,duration
} finally {Pop-Location}


