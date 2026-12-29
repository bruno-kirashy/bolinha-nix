@echo off
rem Cria o "Nix.exe" com o compilador que ja vem no Windows. Feche a Nix antes.
cd /d "%~dp0"
"%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /codepage:65001 /unsafe /optimize+ /target:winexe /out:"Nix.exe" /win32icon:nix.ico /r:System.Windows.Forms.dll /r:System.Drawing.dll /r:"%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\WPF\System.Speech.dll" /res:nix.png,nix.png /res:voz.wav,voz.wav nix.cs guia.cs menu.cs atualizar.cs
