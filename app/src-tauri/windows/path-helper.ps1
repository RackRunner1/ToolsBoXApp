param(
    [Parameter(Mandatory = $true)][ValidateSet('add', 'remove')][string]$Action,
    [Parameter(Mandatory = $true)][string]$Dir
)

$ErrorActionPreference = 'SilentlyContinue'

$target = $Dir.TrimEnd('\')
$current = [Environment]::GetEnvironmentVariable('Path', 'User')
$entries = @()
if ($current) {
    $entries = @($current -split ';' | Where-Object { $_ -ne '' -and $_.TrimEnd('\') -ine $target })
}
if ($Action -eq 'add') {
    $entries += $target
}
[Environment]::SetEnvironmentVariable('Path', ($entries -join ';'), 'User')

# Search aliases are stored in the Start Menu shortcut Comment field so Windows
# Search finds the app when typing "tbx", "tbxm" or "tbxa" while the shortcut
# itself keeps its clean "ToolsBoXApp" display name.
$defaultShortcutName = "ToolsBoXApp.lnk"
$legacyAliasShortcutName = "ToolsBoXApp (tbx, tbxm, tbxa).lnk"
$shortcutComment = "ToolsBoXApp tbx tbxm tbxa"
$programsDir = [Environment]::GetFolderPath('Programs')
$shell = New-Object -ComObject WScript.Shell

function Get-ShortcutFile([string]$root, [string]$name) {
    if (-not $root -or -not (Test-Path -LiteralPath $root)) { return $null }
    return Get-ChildItem -LiteralPath $root -Recurse -File -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -ieq $name } |
        Select-Object -First 1
}

if ($Action -eq 'add') {
    if ($programsDir -and (Test-Path -LiteralPath $programsDir)) {
        $shortcut = Get-ShortcutFile $programsDir $defaultShortcutName

        # Clean up the old renamed-shortcut approach if it was ever installed.
        $legacy = Get-ShortcutFile $programsDir $legacyAliasShortcutName
        if ($legacy) {
            if (-not $shortcut) {
                $restoredPath = Join-Path $legacy.DirectoryName $defaultShortcutName
                Move-Item -LiteralPath $legacy.FullName -Destination $restoredPath -Force
                $shortcut = Get-Item -LiteralPath $restoredPath
            } else {
                Remove-Item -LiteralPath $legacy.FullName -Force
            }
        }

        if ($shortcut) {
            $link = $shell.CreateShortcut($shortcut.FullName)
            $link.Description = $shortcutComment
            $link.Save()
        }
    }

    # App Paths lets Win+R resolve "tbxa" and "tbxm" directly.
    $appPathsRoot = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths'
    $executables = @{
        'tbxa.exe' = Join-Path $target 'tbxa.exe'
        'tbxm.exe' = Join-Path $target 'tbxm.exe'
    }
    foreach ($entry in $executables.GetEnumerator()) {
        if (Test-Path -LiteralPath $entry.Value) {
            $key = Join-Path $appPathsRoot $entry.Key
            New-Item -Path $key -Force | Out-Null
            Set-Item -LiteralPath $key -Value $entry.Value
            Set-ItemProperty -LiteralPath $key -Name 'Path' -Value $target
        }
    }
} else {
    if ($programsDir -and (Test-Path -LiteralPath $programsDir)) {
        $legacy = Get-ShortcutFile $programsDir $legacyAliasShortcutName
        if ($legacy) {
            Remove-Item -LiteralPath $legacy.FullName -Force
        }
    }

    $appPathsRoot = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths'
    foreach ($name in @('tbxa.exe', 'tbxm.exe', 'ToolsBoXApp.exe', 'toolsboxapp.exe')) {
        $key = Join-Path $appPathsRoot $name
        if (Test-Path -LiteralPath $key) {
            $value = (Get-Item -LiteralPath $key).GetValue('')
            if (-not $value -or $value.ToLowerInvariant().StartsWith($target.ToLowerInvariant() + '\')) {
                Remove-Item -LiteralPath $key -Recurse -Force
            }
        }
    }
}
