param([string]$Out)
Add-Type -AssemblyName System.Speech
$f = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(48000,'Sixteen','Mono')
$i = 0
Get-Content -Encoding UTF8 "$PSScriptRoot\sentences_en.txt" | ForEach-Object {
  foreach ($v in 'David','Zira') {
    $s = New-Object System.Speech.Synthesis.SpeechSynthesizer
    $s.SelectVoice("Microsoft $v Desktop")
    $s.SetOutputToWaveFile("$Out\$('{0:d2}' -f $i)_$v.wav", $f)
    $s.Speak($_); $s.Dispose()
  }
  $i++
}
