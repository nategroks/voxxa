## voxxa __VERSION__ for Windows

voxxa listens to the singing and teaching, and tells your presentation software when to change the slide. Today it changes slides for the songs only: slides for the teaching are not built yet. It runs on your own PC, and what it hears never leaves it.

You need Windows 11, or Windows 10 version 2004 or later, on a 64-bit PC with a processor that has AVX2. Most PCs sold since about 2015 have it.

### Put it on your PC

1. Do this on a weekday, not just before a service.
2. Download `__FILE__` below and open it.
3. Windows may say "Windows protected your PC", because the file is not signed. Press **More info**, then **Run anyway**.
4. voxxa may say that it needs a free helper file from Microsoft. Press **OK**. Windows then asks if that is all right: press **Yes**. You need the internet for this. If Windows asks for an administrator's password, ask the person who looks after the PC.
5. Is an older voxxa on the PC? Close it first. When the setup says that it is installed, choose **Do not uninstall**: the new one takes its place, and your settings stay.

**Check for updates** in an older voxxa does not find this version. Download it here.

### Is it the right file?

Open PowerShell in the folder of the download and type `Get-FileHash __FILE__`. It must show:

`__SHA256__`

### Licence

voxxa is free software under the [GNU General Public License, version 3 or later](https://github.com/nategroks/voxxa/blob/__COMMIT__/LICENSE). This file was made from the source at [__COMMIT__](https://github.com/nategroks/voxxa/tree/__COMMIT__). `THIRD-PARTY-NOTICES.txt` names what others made.
