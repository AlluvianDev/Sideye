# Windows release maintainer utility. No upload or publication.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^v[0-9]+\.[0-9]+\.[0-9]+$')][string]$Tag,
    [Parameter(Mandatory)][string]$Executable,
    [Parameter(Mandatory)][string]$KeyFile
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Security.Cryptography.ProtectedData
$binary = (Resolve-Path -LiteralPath $Executable).Path
if ([IO.Path]::GetFileName($binary) -ne 'Sideye-windows-x64.exe') {
    throw 'Use the stable release asset name Sideye-windows-x64.exe.'
}
$blob = [IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $KeyFile).Path)
$js = @'
const fs = require("node:fs");
const crypto = require("node:crypto");
const [tag, exe] = process.argv.slice(1);
const key = crypto.createPrivateKey({key:Buffer.from(fs.readFileSync(0,"utf8").trim(),"base64"), type:"pkcs8", format:"der"});
const public = crypto.createPublicKey(key).export({format:"der",type:"spki"}).subarray(-32);
if(public.toString("hex") !== "50a2d42f75159ca5a1c9e8d2e3e861ad5402c25b209f227db4f082f0bc8bc0e7") throw Error("Wrong signing key");
const msg = Buffer.concat([Buffer.from(tag+"\n"),fs.readFileSync(exe)]);
const sig = crypto.sign(null,msg,key);
if(!crypto.verify(null,msg,crypto.createPublicKey(key),sig))throw Error("Verification failed");
fs.writeFileSync(exe+".sig",sig,{flag:"wx"});
'@
$secret = [Security.Cryptography.ProtectedData]::Unprotect($blob, $null, [Security.Cryptography.DataProtectionScope]::CurrentUser)
try {
    [Convert]::ToBase64String($secret) | node -e $js $Tag $binary
    if ($LASTEXITCODE -ne 0) { throw 'Failed to sign executable.' }
} finally {
    [Array]::Clear($secret, 0, $secret.Length)
}
Get-FileHash -LiteralPath $binary
