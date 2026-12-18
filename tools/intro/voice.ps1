# The pirate broadcast lines from the Windows David voice: PLACEHOLDER, record a real voice before release.
# voice.ps1 -Out DIR -CueSheet voice.json  ->  DIR/<id>.wav (22 kHz mono)
param([string]$Out, [string]$CueSheet)
Add-Type -AssemblyName System.Speech
New-Item -ItemType Directory -Force $Out | Out-Null
$sheet = Get-Content $CueSheet -Raw | ConvertFrom-Json
$fmt = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(22050, 'Sixteen', 'Mono')
foreach ($line in $sheet.voice) {
  $s = New-Object System.Speech.Synthesis.SpeechSynthesizer
  $s.SelectVoice('Microsoft David Desktop'); $s.Rate = $line.rate
  $s.SetOutputToWaveFile((Join-Path $Out "$($line.id).wav"), $fmt)
  $say = if ($line.say) { $line.say } else { $line.text }
  $s.Speak($say); $s.Dispose()
}
