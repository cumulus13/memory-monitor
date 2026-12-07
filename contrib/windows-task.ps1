# Run in an elevated PowerShell. Starts Memory Monitor at boot with highest privileges (needed for the full cleanup).
$exe = "C:\Tools\memory-monitor\memory-monitor.exe"
$cfg = "C:\ProgramData\memory-monitor\config.ini"
$action    = New-ScheduledTaskAction -Execute $exe -Argument "--config `"$cfg`""
$trigger   = New-ScheduledTaskTrigger -AtStartup
$principal = New-ScheduledTaskPrincipal -UserId "SYSTEM" -RunLevel Highest
$settings  = New-ScheduledTaskSettingsSet -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1) -ExecutionTimeLimit ([TimeSpan]::Zero)
Register-ScheduledTask -TaskName "MemoryMonitor" -Action $action -Trigger $trigger -Principal $principal -Settings $settings
Start-ScheduledTask -TaskName "MemoryMonitor"
