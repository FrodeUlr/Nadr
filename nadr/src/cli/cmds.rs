use super::styles;
use clap::{Parser, Subcommand};
use nadr_shared::constants::DEFAULT_PYTHON_VERSION;
use styles::custom_styles;

/// Command Line Interface for Nadr
#[derive(Debug, Parser)]
#[command(
    version,
    long_about = None,
    propagate_version = true,
    arg_required_else_help = true,
    author = env!("CARGO_PKG_AUTHORS"),
    about = "A simple CLI to manage Python virtual enviroonments using Astral UV (Nadr means “snake” in Old Norse)",
    styles = custom_styles()
)]
pub struct Cli {
    #[command(subcommand)]
    pub commands: Option<Commands>,
}

/// Nadr top level commands
///
/// # Usage
/// * `nadr uv` - UV management commands
/// * `nadr venv` - Virtual environment management commands
/// * `nadr complete` - Shell completion script generation
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// UV management commands
    ///
    /// # Usage
    /// * `nadr uv` - Work with Astral UV
    /// * `nadr u` - Work with Astral UV (alias)
    #[command(
        visible_alias = "u",
        about = "Commands for managing UV",
        long_about = "This command group contains commands for managing Astral UV"
    )]
    Uv {
        #[command(subcommand)]
        command: UvCommands,
    },
    /// Virtual environment management commands
    ///
    /// # Usage
    /// * `nadr venv` - Manage Python virtual environments
    /// * `nadr v` - Manage Python virtual environments (alias)
    #[command(
        visible_alias = "v",
        about = "Commands for managing virtual environments",
        long_about = "This command group contains commands for managing Python virtual environments"
    )]
    Venv {
        #[command(subcommand)]
        command: VenvCommands,
    },
    /// Shell completion script generation
    ///
    /// # Usage
    /// * `nadr complete bash` - Generate bash completion script
    /// * `nadr c zsh` - Generate zsh completion script (alias)
    /// * `nadr complete` - Generate bash completion script (default)
    /// * `nadr c powershell` - Generate powershell completion script (alias)
    /// * `nadr complete fish` - Generate fish completion script
    /// * `nadr complete elvish` - Generate elvish completion script
    #[command(
        visible_alias = "c",
        about = "Generate shell completion script",
        long_about = "Generates shell completion script for supported shells (bash, zsh, fish, powershell and elvish).\n\n\
            To enable completion, run:\n\
            nadr complete <shell> > ~/.nadr-completion.<shell>\n\
            Then add 'source ~/.nadr-completion.<shell>' to your shell config file (e.g., .bashrc, .zshrc, or .config/fish/config.fish).\n\
            Reload your shell to activate completions."
    )]
    Complete {
        #[arg(help = "Shell type", value_parser = ["bash", "zsh", "fish", "powershell", "elvish"], default_value = "bash")]
        shell: Option<String>,
    },
    /// Launch the terminal user interface
    ///
    /// # Usage
    /// * `nadr tui` - Launch the TUI to manage environments and UV
    #[command(
        about = "Launch the terminal user interface",
        long_about = "Launches an interactive terminal user interface to list and manage Python virtual environments and Astral UV"
    )]
    Tui,
}

/// UV management commands
///
/// # Usage
/// * `nadr uv` - UV management commands
/// * `nadr u` - UV management commands (alias)
#[derive(Subcommand, Debug)]
pub enum UvCommands {
    /// Install Astral UV
    ///
    /// # Usage
    /// * `nadr uv install` - Install Astral UV
    /// * `nadr u i` - Install Astral UV (alias)
    #[command(
        visible_alias = "i",
        about = "Install Astral UV",
        long_about = "This command installs Astral UV"
    )]
    Install,
    /// Update Astral UV
    ///
    /// # Usage
    /// * `nadr uv update` - Update Astral UV
    /// * `nadr u up` - Update Astral UV (alias)
    #[command(
        visible_alias = "up",
        about = "Update Astral UV",
        long_about = "This command updates Astral UV"
    )]
    Update,
    /// Uninstall Astral UV
    ///
    /// # Usage
    /// * `nadr uv uninstall` - Uninstall Astral UV
    /// * `nadr u u` - Uninstall Astral UV (alias)
    #[command(
        visible_alias = "u",
        about = "Uninstall Astral UV",
        long_about = "This command uninstalls Astral UV"
    )]
    Uninstall,
    /// Check if Astral UV is installed
    ///
    /// # Usage
    /// * `nadr uv check` - Check if Astral UV is installed
    /// * `nadr u c` - Check if Astral UV is installed (alias)
    #[command(
        visible_alias = "c",
        about = "Check Astral UV",
        long_about = "This command checks if Astral UV is installed"
    )]
    Check,
}

/// Virtual environment management commands
///
/// # Usage
/// * `nadr venv` - Virtual environment management commands
#[derive(Subcommand, Debug)]
pub enum VenvCommands {
    /// Create a new virtual environment
    ///
    /// # Usage
    /// * `nadr venv create myenv -v 3.9 -p numpy pandas` - Create a virtual environment named `myenv` with Python 3.9 and install `numpy` and `pandas`
    /// * `nadr v c myenv --requirements requirements.txt` - Create a virtual environment named `myenv` and install packages from `requirements.txt` (alias)
    /// * `nadr v c -n myenv -v 3.8 -d -p flask django` - Create a virtual environment named `myenv` with Python 3.8 and install default packages along with `flask` and `django` (alias)
    #[command(
        visible_alias = "c",
        about = "Create a new python virtual environment",
        long_about = "This command creates a new python virtual environment"
    )]
    Create {
        #[arg(short, long, help = "Name of the virtual environment")]
        name: Option<String>,
        #[arg(
            short = 'v',
            visible_alias = "pv",
            long,
            help = "Python version to use",
            default_value = DEFAULT_PYTHON_VERSION
        )]
        python_version: String,
        #[arg(
            short = 'p',
            visible_alias = "pkg",
            long,
            help = "Packages to install",
            num_args = 1..
        )]
        packages: Vec<String>,
        #[arg(
            short = 'r',
            long,
            help = "Requirements file to install packages from",
            default_value = ""
        )]
        requirements: String,
        #[arg(index = 1, help = "Name of the virtual environment")]
        name_pos: Option<String>,
        #[arg(short, long, help = "Use default packages")]
        default: bool,
    },
    /// Delete a virtual environment
    ///
    /// # Usage
    /// * `nadr venv delete myenv` - Delete the virtual environment named `myenv`
    /// * `nadr v d -n myenv` - Delete the virtual environment named `myenv` (alias)
    /// * `nadr v d` - List virtual environments and prompt to select one to delete (alias)
    #[command(
        visible_aliases = ["d", "del"],
        about = "Delete a python virtual environment",
        long_about = "This command deletes a python virtual environment"
    )]
    Delete {
        #[arg(short, long, help = "Name of the virtual environment")]
        name: Option<String>,
        #[arg(index = 1, help = "Name of the virtual environment")]
        name_pos: Option<String>,
    },
    /// List all virtual environments
    ///
    /// # Usage
    /// * `nadr venv list` - List all python virtual environments
    /// * `nadr v l` - List all python virtual environments (alias)
    #[command(
        visible_aliases = ["l", "ls"],
        about = "List all python virtual environments",
        long_about = "This command lists all python virtual environments"
    )]
    List,
    /// Activate a virtual environment
    ///
    /// # Usage
    /// * `nadr venv activate myenv` - Activate the virtual environment named `myenv`
    /// * `nadr v a -n myenv` - Activate the virtual environment named `myenv` (alias)
    /// * `nadr v a` - List virtual environments and prompt to select one to activate (alias)
    #[command(
        visible_alias = "a",
        about = "Activate a python virtual environment",
        long_about = "This command activates a python virtual environment in its own shell"
    )]
    Activate {
        #[arg(short, long, help = "Name of the virtual environment")]
        name: Option<String>,
        #[arg(index = 1, help = "Name of the virtual environment")]
        name_pos: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_cli() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }
}
