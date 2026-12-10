//! `reflex.exe` — um exe, vários modos (§5.3). O modo vem da linha de comando:
//!
//! | sem argumento | janela principal (abas Conectar / Esta máquina) |
//! | `--service`   | serviço do Windows (sessão 0): supervisor + pipe + SAS |
//! | `--agent`     | sessão do console, SYSTEM: servidor, captura, input |
//! | `--user`      | sessão do console, usuário logado: clipboard e arquivos |
//! | `--install`, `--uninstall`, `--my-id`, `--add-user`, `--status` | ver [`cli`] |
//! | `--admin <ip> …` | administração remota por linha de comando |
//!
//! O supervisor (serviço) mantém um `--agent` e um `--user` na sessão de
//! console ativa e os relança quando a sessão troca (§4.1).

use crate::{admin, cli, logger, probe};

/// O `main` do reflex.exe: escolhe o modo e sai com o código dele.
pub fn main() {
    // Saída do console em UTF-8 (acentos certos no cmd/PowerShell).
    #[cfg(windows)]
    unsafe {
        let _ = windows::Win32::System::Console::SetConsoleOutputCP(65001);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str);
    let rc = match mode {
        Some(m @ ("--service" | "--agent" | "--user" | "--install" | "--uninstall" | "--add-user" | "--status" | "--baixar-openh264" | "--login-service" | "--install-login" | "--uninstall-login")) => host_mode(m, &args[1..]),
        Some("--my-id") => report(cli::my_id()),
        Some("--probe") => report(probe::run(&args[1..])),
        Some("--connect") => {
            logger::init("ui", false);
            release_own_console();
            match args.get(1) {
                Some(address) => {
                    crate::generated::principal::conectar_direto(address);
                    run_interface()
                }
                None => report(Err("uso: reflex --connect <ip ou nome[:porta]>".into())),
            }
        }
        Some("--admin") => report(admin::run(&args[1..])),
        Some("--politicas") => report(crate::politicas::run(&args[1..])),
        // A pergunta "deixar entrar?" que o agente abre na sessão do usuário.
        Some("--confirmar") => {
            logger::init("ui", false);
            release_own_console();
            match crate::confirmacao::ler(&args[1..]) {
                Ok(pedido) => {
                    crate::confirmacao::definir(pedido);
                    run_confirmar()
                }
                Err(e) => report(Err(e)),
            }
        }
        Some("--help") | Some("-h") => {
            print_help();
            0
        }
        // Sem modo, a janela. Os `--aylis-…` são da IDE (o Executar passa a porta
        // do canal de desenvolvimento) e o próprio Aylis os lê.
        m if m.is_none_or(|m| m.starts_with("--aylis-")) => {
            logger::init("ui", false);
            release_own_console();
            run_interface()
        }
        other => {
            eprintln!("modo desconhecido: {}", other.unwrap_or_default());
            print_help();
            2
        }
    };
    log::logger().flush();
    std::process::exit(rc);
}

/// Os modos do lado controlado: serviço, agente, processo do usuário e a
/// instalação.
#[cfg(windows)]
fn host_mode(mode: &str, args: &[String]) -> i32 {
    use crate::{agent, install, service, user};
    match mode {
        "--service" => {
            logger::init("service", true);
            service::run_service()
        }
        "--agent" => {
            logger::init("agent", true);
            agent::run()
        }
        "--user" => {
            logger::init("user", false);
            user::run()
        }
        "--install" => {
            // O "Ativar acesso" roda isto elevado e sem janela: o motivo de uma falha fica no log.
            logger::init("install", true);
            report(install::install())
        }
        "--uninstall" => report(install::uninstall()),
        "--add-user" => report(cli::add_user(args)),
        "--status" => report(cli::status()),
        // No Windows o serviço já atende a tela de login (roda como SYSTEM).
        m @ ("--login-service" | "--install-login" | "--uninstall-login") => report(Err(format!("{m}: só existe no Linux (no Windows o serviço já atende a tela de login)"))),
        _ => report(install::download_openh264(args)),
    }
}

/// Linux: o agente roda como o usuário da sessão gráfica, lançado pelo
/// systemd do usuário — não há serviço do sistema nem processo do usuário à
/// parte (docs/linux.md).
#[cfg(target_os = "linux")]
fn host_mode(mode: &str, args: &[String]) -> i32 {
    use crate::{agent, install_linux};
    match mode {
        "--agent" => {
            logger::init("agent", true);
            agent::run()
        }
        "--install" => report(install_linux::install()),
        "--uninstall" => report(install_linux::uninstall()),
        "--add-user" => report(cli::add_user(args)),
        "--status" => report(cli::status()),
        // O serviço da tela de login (root, pelo systemd do sistema).
        "--login-service" => {
            logger::init("login", true);
            match args.first() {
                Some(user) => agent::run_login(user),
                None => report(Err("uso: reflex --login-service <usuário>".into())),
            }
        }
        // Pelo pkexec, a partir do --install: liga e desliga o serviço da tela de login.
        "--install-login" => match args {
            [user, home] => report(install_linux::install_login(user, home)),
            _ => report(Err("uso: reflex --install-login <usuário> <pasta pessoal>".into())),
        },
        "--uninstall-login" => report(install_linux::uninstall_login()),
        other => report(Err(format!("{other}: não existe no Linux (o agente roda pelo systemd do usuário: reflex --install)"))),
    }
}

/// Interface sem janela de console. No Windows 11 24H2+ o manifesto
/// (`consoleAllocationPolicy`) já evita o console; em versões anteriores, se o
/// console foi criado só pra este processo (aberto pelo Explorer), solta.
/// Aberto num terminal, o console é do terminal e fica. No Linux não há o que
/// soltar.
#[cfg(not(windows))]
fn release_own_console() {}

#[cfg(windows)]
fn release_own_console() {
    use windows::Win32::System::Console::{FreeConsole, GetConsoleProcessList};
    let mut pids = [0u32; 2];
    let attached = unsafe { GetConsoleProcessList(&mut pids) };
    if attached == 1 {
        unsafe {
            let _ = FreeConsole();
        }
    }
}

/// A janela principal (o projeto do Aylis) até ela fechar.
fn run_interface() -> i32 {
    match crate::app().and_then(|app| app.run()) {
        Ok(()) => 0,
        Err(e) => {
            log::error!("interface: {e}");
            1
        }
    }
}

/// Só a janela de pergunta (ela é o form principal) até responderem; sai
/// com a resposta ([`crate::confirmacao::codigo_de_saida`]).
fn run_confirmar() -> i32 {
    let rodou = crate::app().and_then(|mut app| {
        let form = crate::generated::FrmConfirmar::create(&mut app.ui)?;
        app.main_form = form;
        app.ui.set_main_form(form);
        app.run()
    });
    if let Err(e) = rodou {
        log::error!("pergunta: {e}");
        return 1;
    }
    crate::confirmacao::codigo_de_saida()
}

fn report(r: Result<(), String>) -> i32 {
    match r {
        Ok(()) => 0,
        Err(e) => {
            log::error!("{e}");
            eprintln!("erro: {e}");
            1
        }
    }
}

fn print_help() {
    println!(
        "reflex {}\n
  reflex                                   janela principal
  reflex --my-id                           ID de acesso deste viewer
  reflex --install                         instala e inicia o serviço (admin)
  reflex --uninstall                       remove o serviço (admin)
  reflex --add-user <ID> <nome> <nível>    cadastra usuário: master | full | view (admin)
  reflex --status                          estado, ID da máquina e usuários (admin)
  reflex --baixar-openh264 [pasta]         baixa o encoder H.264 por CPU da Cisco (o --install já baixa)
  reflex --admin <endereço> <comando>      administra outra máquina como master (users list/add/remove…)
  reflex --politicas [pasta]               grava os modelos da GPO (ADMX/ADML) da conta do domínio
  reflex --connect <endereço>              abre direto a janela de vídeo conectada
  reflex --probe <endereço> [seg] [png]    conecta sem janela, mede e salva o último quadro
        [--drag | --motion | --typing]    animação contínua, menu Iniciar ou digitação
        [--refine=off|leve|padrao|max]    nitidez com a tela parada
        [--cor=444] [--tamanho=1536x864@150]  cor completa; resolução remota igual à janela
        [--copiar=TEXTO]                  copia TEXTO pro clipboard de lá
        [--medir-imagem]                  o host mede também a imagem sem perda (lz4, zstd)
        [--codec=h264|hevc|av1|sem-perda] fixa o codec (padrão: o automático)
        [--banda=KB/s]                    lê o vídeo devagar, como uma rede lenta

Os modos --service, --agent e --user são iniciados pelo próprio Reflex.",
        env!("CARGO_PKG_VERSION")
    );
}
