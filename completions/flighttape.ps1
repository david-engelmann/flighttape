# PowerShell completion for flighttape
Register-ArgumentCompleter -Native -CommandName flighttape -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $elements = $commandAst.CommandElements
    $subMap = @{
        'convert' = @('--harness', '--classify-tools', '-o', '--output', '-h', '--help')
        'convert-dir' = @('--harness', '--classify-tools', '-o', '--output-dir', '-h', '--help')
        'validate' = @('-h', '--help')
        'digest' = @('-h', '--help')
        'verify' = @('-h', '--help')
        'play' = @('-h', '--help')
        'compare' = @('--check', '-h', '--help')
        'rollup' = @('-h', '--help')
        'slice' = @('--from', '--to', '--kind', '-o', '--output', '-h', '--help')
        'screen' = @('-o', '--output', '-h', '--help')
        'export-html' = @('-o', '--output', '-h', '--help')
        'completions' = @('bash', 'zsh', 'fish', 'powershell', '-h', '--help')
        'mcp' = @('-h', '--help')
        'mcp-config' = @('claude-code', 'codex', 'cursor', 'gemini', '-h', '--help')
    }
    if ($elements.Count -le 1 -or ($elements.Count -eq 2 -and $wordToComplete.Length -gt 0 -and -not $subMap.ContainsKey($elements[1].Extent.Text))) {
        $candidates = @('convert', 'convert-dir', 'validate', 'digest', 'verify', 'play', 'compare', 'rollup', 'slice', 'screen', 'export-html', 'completions', 'mcp', 'mcp-config', '-h', '--help', '-V', '--version')
    } else {
        $sub = $elements[1].Extent.Text
        if ($subMap.ContainsKey($sub)) {
            $candidates = $subMap[$sub]
        } else {
            $candidates = @('-h', '--help')
        }
    }
    $candidates | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
    }
}
