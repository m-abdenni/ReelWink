param([Parameter(Mandatory)][string]$FFmpegRoot)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$target = 'x86_64-pc-windows-gnu'
cargo build --locked --release --target $target
if ($LASTEXITCODE) { throw 'Build failed' }
$dir = New-Item -ItemType Directory -Force dist
Copy-Item "target\$target\release\reelwink.exe" $dir
Copy-Item "$FFmpegRoot\bin\ffmpeg.exe" $dir
Copy-Item "$FFmpegRoot\LICENSE" "$dir\COPYING.txt"
Copy-Item "$FFmpegRoot\README.txt" "$dir\FFmpeg.txt"
Set-Location $dir
try {
 $files = @('reelwink.exe','ffmpeg.exe','COPYING.txt','FFmpeg.txt')
 @('.OPTION EXPLICIT','.Set CabinetNameTemplate=payload.cab','.Set DiskDirectoryTemplate=.','.Set CompressionType=MSZIP','.Set Cabinet=on','.Set Compress=on','.Set MaxDiskSize=0') + $files | Set-Content payload.ddf -Encoding Ascii
 makecab.exe /F payload.ddf | Select-Object -Last 4
 if ($LASTEXITCODE) { throw 'Cabinet creation failed' }
 $engine = New-Object -ComObject WindowsInstaller.Installer
 $msi = "$dir\ReelWink.msi"
 if(Test-Path -LiteralPath $msi){Move-Item -LiteralPath $msi -Destination "$PSScriptRoot\target\previous.msi" -Force}
 $db = $engine.OpenDatabase($msi,3)
 function Invoke-MsiSql([string]$sql) {
   $view = $db.OpenView($sql)
   $view.Execute()
   $view.Close()
 }
 function Add-MsiRows($table,$definition,$rows) {
   $tick = [char]96
   $cols = @()
   $defs = @()
   foreach($col in $definition.Split(',')){
     $name,$type = $col.Split(' ',2)
     $cols += "$tick$name$tick"
     $defs += "$tick$name$tick $type"
   }
   Invoke-MsiSql "CREATE TABLE $tick$table$tick ($($defs -join ',') PRIMARY KEY $($cols[0]))"
   foreach($row in $rows){
     Invoke-MsiSql "INSERT INTO $tick$table$tick ($($cols -join ',')) VALUES ($row)"
   }
 }
 $code = [guid]::NewGuid().ToString('B').ToUpper()
 Add-MsiRows Property 'Property CHAR(72) NOT NULL,Value CHAR(0) NOT NULL' @(
  "'ProductName','ReelWink'","'ProductCode','{F9A54E88-F9E0-4B9B-BE07-8038B6478747}'","'ProductVersion','0.1.0'","'ProductLanguage','1033'","'Manufacturer','Mohamed Ait Abdenni'","'UpgradeCode','{11A1946B-F8CB-498D-8F6C-4251DC5142B9}'")
 Add-MsiRows Directory 'Directory CHAR(72) NOT NULL,Directory_Parent CHAR(72),DefaultDir CHAR(255) NOT NULL' @(
 "'TARGETDIR',NULL,'SourceDir'","'LocalAppDataFolder','TARGETDIR','.'","'INSTALLDIR','LocalAppDataFolder','REELWI~1|ReelWink'","'DesktopFolder','TARGETDIR','.'","'ProgramMenuFolder','TARGETDIR','.'")
 Add-MsiRows Feature 'Feature CHAR(38) NOT NULL,Feature_Parent CHAR(38),Title CHAR(64),Description CHAR(255),Display SHORT,Level SHORT NOT NULL,Directory_ CHAR(72),Attributes SHORT NOT NULL' @("'Studio',NULL,'ReelWink',NULL,1,1,'INSTALLDIR',0")
 Add-MsiRows Component 'Component CHAR(72) NOT NULL,ComponentId CHAR(38),Directory_ CHAR(72) NOT NULL,Attributes SHORT NOT NULL,Condition CHAR(255),KeyPath CHAR(72)' @("'App','{92D641B3-72A5-4F8D-91C1-94799422E530}','INSTALLDIR',256,NULL,'reelwink.exe'")
 Add-MsiRows FeatureComponents 'Feature_ CHAR(38) NOT NULL,Component_ CHAR(72) NOT NULL' @("'Studio','App'")
 $i=0
 $rows = foreach($f in $files){
   $i++
   $name=if($i -eq 1){'REELWI~1.EXE|reelwink.exe'}else{$f}
   "'$f','App','$name',$((Get-Item $f).Length),NULL,NULL,16384,$i"
 }
 Add-MsiRows File 'File CHAR(72) NOT NULL,Component_ CHAR(72) NOT NULL,FileName CHAR(255) NOT NULL,FileSize LONG NOT NULL,Version CHAR(72),Language CHAR(20),Attributes SHORT,Sequence SHORT NOT NULL' $rows
 Add-MsiRows Media 'DiskId SHORT NOT NULL,LastSequence LONG NOT NULL,DiskPrompt CHAR(64),Cabinet CHAR(255),VolumeLabel CHAR(32),Source CHAR(72)' @("1,4,NULL,'#payload.cab',NULL,NULL")
 Add-MsiRows Shortcut 'Shortcut CHAR(72) NOT NULL,Directory_ CHAR(72) NOT NULL,Name CHAR(128) NOT NULL,Component_ CHAR(72) NOT NULL,Target CHAR(72) NOT NULL,Arguments CHAR(255),Description CHAR(255),Hotkey SHORT,Icon_ CHAR(72),IconIndex SHORT,ShowCmd SHORT,WkDir CHAR(72)' @(
 "'Desk','DesktopFolder','REELWI~1|ReelWink','App','[#reelwink.exe]',NULL,'Recording studio',NULL,NULL,NULL,1,'INSTALLDIR'",
 "'Menu','ProgramMenuFolder','REELWI~1|ReelWink','App','[#reelwink.exe]',NULL,'Recording studio',NULL,NULL,NULL,1,'INSTALLDIR'")
 $seq=0
 $actions=foreach($a in 'CostInitialize','FileCost','CostFinalize','InstallValidate','InstallInitialize','ProcessComponents','UnpublishFeatures','RemoveShortcuts','RemoveFiles','InstallFiles','CreateShortcuts','RegisterUser','RegisterProduct','PublishFeatures','PublishProduct','InstallFinalize'){
   $seq+=100
   "'$a',NULL,$seq"
 }
 Add-MsiRows InstallExecuteSequence 'Action CHAR(72) NOT NULL,Condition CHAR(255),Sequence SHORT' $actions
 $rec=$engine.CreateRecord(1)
 $rec.SetStream(1,"$dir\payload.cab")
 $view=$db.OpenView("INSERT INTO _Streams (Name,Data) VALUES ('payload.cab', ?)")
 $view.Execute($rec)
 $view.Close()
 $summary=$db.SummaryInformation(10)
 $summary.Property(2)='Installation Database'
 $summary.Property(3)='ReelWink'
 $summary.Property(4)='Mohamed Ait Abdenni'
 $summary.Property(7)='x64;1033'
 $summary.Property(9)=$code
 $summary.Property(14)=200
 $summary.Property(15)=10
 $summary.Persist()
 Invoke-MsiSql 'CREATE TABLE `Icon` (`Name` CHAR(72) NOT NULL, `Data` OBJECT NOT NULL PRIMARY KEY `Name`)'
 $icon=$engine.CreateRecord(1)
 $icon.SetStream(1,"$PSScriptRoot\assets\reelwink.ico")
 $iconView=$db.OpenView("INSERT INTO ``Icon`` (``Name``,``Data``) VALUES ('ReelWink.ico', ?)")
 $iconView.Execute($icon)
 $iconView.Close()
 Invoke-MsiSql "INSERT INTO Property (Property,Value) VALUES ('ARPPRODUCTICON','ReelWink.ico')"
 $db.Commit()
} finally {Set-Location $PSScriptRoot}
