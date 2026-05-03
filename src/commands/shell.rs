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
REM   Save this as tp.bat in a PATH location, alongside tp.exe.
REM   Then: tp work, tp list, tp add project, etc.

if "%~1"=="" goto help
if /i "%~1"=="back" goto back
if /i "%~1"=="list" goto list
if /i "%~1"=="add" goto add
if /i "%~1"=="remove" goto remove
if /i "%~1"=="open" goto open
if /i "%~1"=="edit" goto edit
if /i "%~1"=="clean" goto clean
if /i "%~1"=="export" goto export
if /i "%~1"=="import" goto import
if "%~1"=="-h" goto help
if "%~1"=="--help" goto help
if /i "%~1"=="shell-integration" goto shelli
if /i "%~1"=="go" goto go

tp.exe %*
goto :eof

:go
    for /f "delims=" %%i in ('tp.exe go %~2') do cd /d "%%i"
    goto :eof

:back
    for /f "delims=" %%i in ('tp.exe back') do cd /d "%%i"
    goto :eof

:list
    tp.exe list
    goto :eof

:add
    tp.exe %*
    goto :eof

:remove
    tp.exe %*
    goto :eof

:open
    tp.exe %*
    goto :eof

:edit
    tp.exe edit
    goto :eof

:clean
    tp.exe %*
    goto :eof

:export
    tp.exe %*
    goto :eof

:import
    tp.exe %*
    goto :eof

:help
    tp.exe --help
    goto :eof

:shelli
    tp.exe shell-integration %~2
    goto :eof
"#;
