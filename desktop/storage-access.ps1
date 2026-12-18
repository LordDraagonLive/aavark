# Run with Windows PowerShell 5.1 under the designated account.
[CmdletBinding()]
param([switch]$Apply)
$ErrorActionPreference = 'Stop'
$me = [Security.Principal.WindowsIdentity]::GetCurrent().User
$ids = @($me.Value,'S-1-5-18','S-1-5-32-544')
$access = [Security.AccessControl.AccessControlSections]::Access
function Protect-AarvakFolder([string]$Path) {
    $acl = [IO.Directory]::GetAccessControl($Path,$access)
    $acl.SetAccessRuleProtection($true,$false)
    foreach($rule in $acl.GetAccessRules($true,$false,[Security.Principal.SecurityIdentifier])) {
        $acl.RemoveAccessRuleSpecific($rule)
    }
    foreach($id in $ids) {
        $acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new(
            [Security.Principal.SecurityIdentifier]::new($id),'FullControl','ContainerInherit,ObjectInherit','None','Allow'))
    }
    [IO.Directory]::SetAccessControl($Path,$acl)
}
function Test-AarvakAccess([string]$Path) {
    $entries = @((Get-Item -LiteralPath $Path -Force)) + @(Get-ChildItem -LiteralPath $Path -Force -Recurse)
    $checked = 0
    foreach($item in $entries){
        $relative = $item.FullName.Substring($Path.Length)
        $rules = $item.GetAccessControl($access).GetAccessRules($true,$true,[Security.Principal.SecurityIdentifier])
        $allowed = @()
        foreach($rule in $rules){
            if($rule.AccessControlType -ne 'Allow'){continue}
            $id = $rule.IdentityReference.Value
            if($relative -match '^\\(View|TauriView)(\\|$)' -and $id -like 'S-1-15-*'){continue}
            if($id -notin $ids){throw 'Unexpected read grant'}
            if($rule.FileSystemRights -eq 'FullControl'){$allowed += $id}
        }
        foreach($id in $ids){if($id -notin $allowed){throw 'Missing required principal'}}
        $checked++
    }
    "Verified permissions on $checked entries"
}
function Restore-AarvakAccess([string]$Path,[string]$Backup){
    $acl=[IO.Directory]::GetAccessControl($Path,$access)
    $acl.SetSecurityDescriptorSddlForm([IO.File]::ReadAllText($Backup),$access)
    [IO.Directory]::SetAccessControl($Path,$acl)
}
function Set-AarvakAccess([string]$Path,[string]$Recovery){
    if((Get-Item -LiteralPath $Path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Linked root'}
    $items = @(Get-ChildItem -LiteralPath $Path -Recurse -Force)
    foreach($item in $items){
        if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Linked child'}
        if($item.Name -eq 'postmaster.pid'){throw 'Database still open'}
        if($item.GetAccessControl($access).AreAccessRulesProtected){throw 'Protected child'}
    }
    if($Apply -and (Get-Process -Name 'Aarvak','aarvak-chat' -ErrorAction SilentlyContinue)){throw 'Close AARVAK first'}
    if(Test-Path -LiteralPath $Recovery){throw 'Backup already exists'}
    [void][IO.Directory]::CreateDirectory($Recovery)
    Protect-AarvakFolder $Recovery
    $file=Join-Path $Recovery 'root.sddl'
    $original=[IO.Directory]::GetAccessControl($Path,$access).GetSecurityDescriptorSddlForm($access)
    [IO.File]::WriteAllText($file,$original)
    if([IO.File]::ReadAllText($file) -cne $original){throw 'Backup verification failed'}
    try {
        Protect-AarvakFolder $Path
        Test-AarvakAccess $Path
    } catch {
        Restore-AarvakAccess $Path $file
        throw
    }
}
if($Apply){
    $base=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Aarvak'
    if((Get-Item -LiteralPath $base).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Linked parent'}
    Set-AarvakAccess (Join-Path $base 'Chat') (Join-Path $base 'ChatPermissions-v1')
} else {
    $test=Join-Path ([IO.Path]::GetTempPath()) ('aarvak-access-'+[guid]::NewGuid().ToString('N'))
    $folder=Join-Path $test 'Chat'
    $backup=Join-Path $test 'Backup'
    $db=Join-Path $folder 'pg18'
    [void][IO.Directory]::CreateDirectory($db)
    try{
        $acl=[IO.Directory]::GetAccessControl($test,$access)
        $acl.AddAccessRule([Security.AccessControl.FileSystemAccessRule]::new(
            [Security.Principal.SecurityIdentifier]::new('S-1-5-32-545'),'Read','ContainerInherit,ObjectInherit','None','Allow'))
        [IO.Directory]::SetAccessControl($test,$acl)
        [IO.File]::WriteAllText((Join-Path $db 'fixture'),'synthetic')
        $before=[IO.Directory]::GetAccessControl($folder,$access).GetSecurityDescriptorSddlForm($access)
        Set-AarvakAccess $folder $backup
        [IO.File]::WriteAllText((Join-Path $db 'new'),'synthetic')
        Test-AarvakAccess $folder
        Restore-AarvakAccess $folder (Join-Path $backup 'root.sddl')
        if([IO.Directory]::GetAccessControl($folder,$access).GetSecurityDescriptorSddlForm($access) -cne $before){throw 'Restore failed'}
        'Disposable inheritance and rollback passed'
    }finally{
        $actual=(Get-Item -LiteralPath $test).FullName
        if($actual -eq [IO.Path]::GetFullPath($test) -and (Split-Path $actual -Leaf) -match '^aarvak-access-[a-f0-9]{32}$'){
            Remove-Item -LiteralPath $actual -Force -Recurse
        }
    }
}
