#!/usr/bin/env pwsh
<#
.SYNOPSIS
A block comment
#>
param(
    [Parameter(Mandatory = $true)]
    [string]$Name,
    [int]$Count = 3
)

using namespace System.Text

# A comment
function Get-Thing {
    [CmdletBinding()]
    param([string[]]$Items, [switch]$Force)
    begin { $total = 0 }
    process {
        foreach ($item in $Items) {
            if ($item -like "a*" -and -not $Force) {
                $total += 1
            } elseif ($null -eq $item) {
                continue
            } else {
                Write-Output "Item: $($item.Length) `n"
            }
        }
    }
    end { return $total }
}

class Point {
    [int]$X
    Point([int]$x) { $this.X = $x }
    [string] ToString() { return "$($this.X)" }
}

try {
    $map = @{ one = 1; 'two' = @(1, 2, 3) }
    switch ($Count) { 1 { 'one' } default { $map.Keys | ForEach-Object { $_ } } }
    Get-Thing -Items $env:PATH.Split(';') -Force | Out-Null
} catch [System.IO.IOException] {
    throw "failed: $_"
}
