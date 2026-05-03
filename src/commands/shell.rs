use anyhow::Result;

pub fn shell_integration(shell: Option<&str>) -> Result<()> {
    let shell = shell.unwrap_or("bash").to_lowercase();

    let code = match shell.as_str() {
        "bash" | "zsh" => BASH_ZSH_SCRIPT,
        "fish" => FISH_SCRIPT,
        "cmd" | "batch" => CMD_SCRIPT,
        _ => {
            println!("Supported shells: bash, zsh, fish, cmd");
            return Ok(());
        }
    };

    println!("{}", code);
    Ok(())
}

const BASH_ZSH_SCRIPT: &str = r#"# tp - directory jumper
# Add to ~/.bashrc or ~/.zshrc

tp() {
    if [ -z "$1" ]; then
        local target
        target=$(command tp go)
        if [ -n "$target" ]; then
            cd "$target"
        fi
    elif [ "$1" = "back" ] || [ "$1" = "b" ]; then
        cd "$(command tp back)"
    else
        cd "$(command tp go "$1")"
    fi
}
"#;

const FISH_SCRIPT: &str = r#"# tp - directory jumper
# Add to ~/.config/fish/config.fish

function tp
    if test (count $argv) -eq 0
        cd (command tp go)
    else if test "$argv[1]" = "back" -o "$argv[1]" = "b"
        cd (command tp back)
    else
        cd (command tp go $argv[1])
    end
end
"#;

const CMD_SCRIPT: &str = r#"@echo off
REM tp - directory jumper for CMD
REM Usage:
REM   1. Save this as tp.bat in a location in PATH (e.g., C:\Windows\System32)
REM   2. Open CMD and use: tp work  (shorthand for tp go work)
REM   3. For other commands: tp list, tp add, etc.

if "%~1"=="" goto go
if "%~1"=="back" goto back
if "%~1"=="list" goto list
if "%~1"=="add" goto add
if "%~1"=="remove" goto remove
if "%~1"=="open" goto open
if "%~1"=="edit" goto edit
if "%~1"=="clean" goto clean
if "%~1"=="export" goto export
if "%~1"=="import" goto import
if "%~1"=="-h" goto help
if "%~1"=="--help" goto help
if "%~1"=="shell-integration" goto shelli
goto go

:go
    for /f "delims=" %%i in ('tp.exe go %*') do cd /d "%%i"
    goto :eof

:back
    for /f "delims=" %%i in ('tp.exe back') do cd /d "%%i"
    goto :eof

:list
    tp.exe list
    goto :eof

:add
    shift
    tp.exe add %*
    goto :eof

:remove
    shift
    tp.exe remove %*
    goto :eof

:open
    shift
    tp.exe open %*
    goto :eof

:edit
    tp.exe edit
    goto :eof

:clean
    shift
    tp.exe clean %*
    goto :eof

:export
    shift
    tp.exe export %*
    goto :eof

:import
    shift
    tp.exe import %*
    goto :eof

:help
    tp.exe --help
    goto :eof

:shelli
    tp.exe shell-integration
    goto :eof
"#;
