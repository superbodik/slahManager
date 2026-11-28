# slahOS: сборка и флешка

Почему так и какие варианты отбросили — в [ANALYSIS.md](ANALYSIS.md).

Все команды выполняются в **PowerShell от имени администратора** из этой папки. Рабочие файлы складываются в `D:\slahOS`.

```powershell
cd D:\Project\slahManager\windows
Set-ExecutionPolicy -Scope Process Bypass
```

## 1. Скачать официальный ISO

```powershell
.\Get-Iso.ps1
```

Получает ссылку с сайта Microsoft через Fido и качает Windows 11 Pro ru-RU x64 в `D:\slahOS\iso\Win11_ru-RU_x64.iso`. Если Microsoft отказывает по региону, скачай ISO вручную с microsoft.com/software-download/windows11 и положи туда же под этим именем.

## 2. Сохранить драйверы этого ноутбука

```powershell
.\Export-Drivers.ps1
```

Драйверы VPN (Radmin, VeePN и подобные) пропускаются.

## 3. Собрать образы

```powershell
.\Build-SlahOS.ps1 -Variant Gaming
.\Build-SlahOS.ps1 -Variant Core
```

Каждая сборка занимает 30–60 минут и около 40 ГБ на D:. Результат: `D:\slahOS\out\slahOS-Gaming.iso` и `slahOS-Core.iso`. Журнал: `D:\slahOS\work\<вариант>\build.log`.

Для установки на старые ПК без TPM 2.0 или Secure Boot добавь `-BypassRequirements`.

## 4. Проверить в виртуальной машине

```powershell
Enable-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V-All
```

Перезагрузка, затем:

```powershell
.\New-TestVm.ps1 -IsoPath D:\slahOS\out\slahOS-Gaming.iso
```

После проверки Hyper-V можно выключить той же командой с `Disable-`, если мешает играм.

## 5. Сделать флешку

Узнай номер флешки:

```powershell
Get-Disk | Where-Object BusType -eq USB
```

```powershell
.\New-SlahUsb.ps1 -DiskNumber <номер>
```

Скрипт откажется работать с не-USB диском и попросит ввести номер ещё раз. **Всё на флешке будет стёрто.** При первой загрузке с Secure Boot в меню Ventoy один раз выбери регистрацию ключа (Enroll key) и перезагрузись.

## Что происходит при установке

1. Установщик на русском, диск для установки выбираешь сам. Ключ не спрашивается: подставлен общий ключ установки Pro от Microsoft, он только выбирает редакцию. Активирует Windows лицензия самого ПК.
2. Экраны настройки Windows (регион, сеть, аккаунт, конфиденциальность) пропускаются. Создаётся локальный аккаунт `Player` без пароля, и вход происходит сам.
3. Обновления Windows стоят на паузе первые 7 дней, поэтому экран «Получайте новейшие обновления» не появляется.
4. Открывается приветствие slahManager: язык, имя и пароль (аккаунт `Player` переименовывается), выбор твиков, Game Boost и автозапуска.

Готовые ISO нельзя выкладывать в общий доступ: лицензия Microsoft запрещает распространять изменённые образы. Делиться можно этими скриптами.
