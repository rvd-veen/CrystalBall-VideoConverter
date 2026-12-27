Set shell = CreateObject("WScript.Shell")
Set fso = CreateObject("Scripting.FileSystemObject")

scriptPath = fso.BuildPath(fso.GetParentFolderName(WScript.ScriptFullName), "CrystalBall-VideoConverter.ps1")
powershellPath = shell.ExpandEnvironmentStrings("%SystemRoot%") & "\System32\WindowsPowerShell\v1.0\powershell.exe"

command = Chr(34) & powershellPath & Chr(34) & " -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -STA -File " & Chr(34) & scriptPath & Chr(34)
shell.Run command, 0, False
