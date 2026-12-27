Set shell = CreateObject("WScript.Shell")
Set fso = CreateObject("Scripting.FileSystemObject")
script = fso.BuildPath(fso.GetParentFolderName(WScript.ScriptFullName), "CrystalBall-VideoConverter.ps1")
command = """" & shell.ExpandEnvironmentStrings("%SystemRoot%") & "\System32\WindowsPowerShell\v1.0\powershell.exe"""" & " -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -STA -File " & """" & script & """"
shell.Run command, 0, False
