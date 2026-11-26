param([string]$Ver = '0.3.3')
$base = 'C:\Users\Administrator\GrokBot-Apps\ChatNest'
$tag = $Ver.Replace('.', '')
Get-Content "$base\run$tag.out.txt" | ? { $_ -notmatch '"(detail|name|ok)"|^\s*[\[\]{}],?$' }
$r = Get-Content -Raw "$base\wintest$tag\selftest-report.json" | ConvertFrom-Json
"REPORT ok=$($r.ok) seconds=$($r.seconds) steps=$($r.steps.Count)"
$r.steps | ? { -not $_.ok -or $_.name -match 'drag|network|monitor' } | % { $_.name + ' ' + $_.ok + ' ' + $_.detail }
