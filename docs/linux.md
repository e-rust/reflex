# Reflex no Linux

O Reflex roda no Linux como **viewer e host**: conecta em qualquer máquina e é
acessado. Este documento é o plano e o registro do que já foi feito.

## Onde testar

- **Alvo principal: Ubuntu 26.04 LTS** (GNOME 50, só Wayland). Mint e Pop!_OS
  são Ubuntu por baixo; o Debian 12 é da mesma família.
- **Fedora** (só Wayland) e **Mint** (X11) ficam para conferir os extremos.
- O binário é compilado contra a **glibc 2.35** (Ubuntu 22.04), como o Aylis,
  para rodar em todas as distribuições acima.
- A VM de teste é a `claude-vm` (Hyper-V, Default Switch), acessada por SSH com
  a chave `aylis_vm` (usuário `claude`, `sudo` sem senha).

## Sem X11

O Ubuntu 26.04 e o Fedora não têm mais sessão X11 no GNOME. O host nasce no
**Wayland**, por dois caminhos:

| | Como | Pede autorização na tela | Ambientes |
|---|---|---|---|
| **Mutter** (primeiro) | `org.gnome.Mutter.RemoteDesktop` e `org.gnome.Mutter.ScreenCast` pelo D-Bus da sessão: a tela num fluxo do PipeWire (com as áreas alteradas), teclado, mouse e clipboard | não | GNOME (Ubuntu, Debian, Fedora) |
| **Portal** (depois) | `xdg-desktop-portal` RemoteDesktop + ScreenCast, com o *restore token* para não pedir de novo | na 1ª vez | GNOME, KDE, Cinnamon no Wayland... |

É o Mutter que dá o acesso sem ninguém na frente da máquina, como o Reflex faz
no Windows. O X11 (XShm + XDamage + XTest) só se algum ambiente sem Wayland
pedir.

### Tela bloqueada

Com a tela bloqueada, o GNOME **recusa abrir** uma sessão nova do Mutter
(`CreateSession` responde `Session creation inhibited`) e **fecha** a que
estava aberta (o sinal `Closed` da `RemoteDesktop.Session`): sem quadros nem
teclado até desbloquear. Por isso o desbloqueio é **sem vídeo**, por senha:

- o host vê o bloqueio pelo logind (a sessão gráfica do usuário no D-Bus do
  sistema, `LockedHint`) e avisa o viewer (`Control::LockState`, protocolo
  11); o viewer abre a janela "Reflex — senha";
- a senha vai no `Control::Unlock` (só de quem tem a permissão da tela
  segura), o host confere pelo **PAM** (`libpam.so.0` carregada na hora,
  serviço `login`) e desbloqueia pelo `Session.Unlock` do logind (o dono da
  sessão pode, sem root); três senhas erradas esperam 30 s;
- o host percebe o `Closed`, abre outra sessão do Mutter depois do
  desbloqueio e a captura recomeça sozinha.

**Sem ninguém logado** (depois de reiniciar ou sair), não há agente do
usuário: quem atende é o serviço de sistema `reflex-login.service`
(`reflex --login-service <usuário>`, como root), que o "Ativar acesso" instala
pelo `pkexec` (pede a senha de administrador uma vez). Ele só escuta a porta
enquanto o usuário não tem sessão gráfica, lê o `store.json` do usuário sem
gravar e não aceita convite (só IDs já cadastrados). O viewer mostra "está na
tela de login"; com a senha certa, o serviço liga por um instante o login
automático do GDM (cópia do `custom.conf` em `/var/lib/reflex`), reinicia o
`display-manager`, espera a sessão abrir (até 45 s) e devolve o arquivo. Aí
sai, o systemd o reinicia esperando, e o viewer reconecta no agente da
sessão nova.

## O que muda, por área

| Área | Windows | Linux |
|---|---|---|
| Captura | DXGI Desktop Duplication (textura D3D11) | PipeWire do Mutter: BGRA na memória, `SPA_META_VideoDamage` (áreas alteradas) e `SPA_META_Cursor` (o cursor à parte) |
| Codificar | placa (FFmpeg: NVENC/AMF/QSV), openh264, sem perda | openh264 e sem perda pela CPU; VAAPI depois |
| Decodificar (viewer) | FFmpeg (placa ou software), sem perda | **openh264** (decodifica também) e sem perda: sem FFmpeg |
| Teclado e mouse (host) | `SendInput` | `NotifyKeyboardKeycode` / `NotifyPointerMotionAbsolute` do Mutter (sem `uinput`, sem root) |
| Teclas no protocolo | scancode PC (conjunto 1) + estendida | o mesmo no fio; tabela scancode ↔ keycode do evdev nas duas pontas |
| Janela de vídeo (viewer) | eventos do Aylis; o teclado inteiro (Win, Alt+Tab) pelo `KeyboardCapture` | o mesmo |
| Clipboard | API do Windows (todos os formatos) | host: a do Mutter (`SelectionRead`/`SelectionWrite`); viewer: a do Aylis. Texto e imagem primeiro |
| Arquivos copiados | arquivos virtuais colados no Explorer | depois (sem equivalente direto) |
| Processos | serviço (sessão 0) + agente (SYSTEM) + processo do usuário | serviço do **systemd** (root) + agente **como o usuário** da sessão gráfica (precisa do D-Bus dela) |
| Canal entre processos | pipe nomeado com ACL | socket Unix `$XDG_RUNTIME_DIR/reflex.sock` (0600, na pasta 0700 da sessão): só o próprio usuário conecta, e vale como o administrador local (os dados são dele) |
| Segredos em disco | DPAPI | arquivo `0600` do root (máquina) ou do usuário |
| Pastas | `ProgramData\Reflex`, `%LOCALAPPDATA%\Reflex` | `/var/lib/reflex`, `/var/log/reflex`; `$XDG_CONFIG_HOME/reflex`, `$XDG_STATE_HOME/reflex` |
| Instalar | `--install`: serviço, firewall, monitor virtual | `--install`: unidade do systemd, `ufw` se estiver ativo, openh264 da Cisco |
| Tela bloqueada e de login | vídeo da tela segura | sem vídeo: senha pelo PAM, `Session.Unlock` do logind; na tela de login, o serviço `reflex-login` entra pelo login automático do GDM |
| Ctrl+Alt+Del, monitor virtual | sim | depois (tela sem monitor por um compositor sem saída) |

## O motor do host

O motor (`host/engine.rs`) fala com a **tela** (`host/screen.rs`), que tem a
mesma interface nos dois sistemas: abrir o monitor, esperar imagem nova (com
as áreas alteradas e o cursor), ler o BGRA das áreas pedidas e, só no
Windows com placa, codificar direto da placa (NV12 no shader).

- Windows (`screen_windows.rs`): DXGI + D3D11;
- Linux (`screen_linux.rs`): o fluxo do PipeWire da sessão do Mutter
  (`media/pipewire.rs`), sempre pelo caminho da CPU.

O resto do motor (ritmo, híbrido, refino, estatísticas) é o mesmo.

## Como usar no Linux

Na sessão gráfica do usuário (GNOME no Wayland), sem root:

```
reflex --install                              # serviço do usuário no systemd
reflex --add-user <ID> <nome> master          # o 1º master; os outros, pelo --admin
reflex --status
```

O serviço (`~/.config/systemd/user/reflex.service`) roda `reflex --agent`
junto com a sessão gráfica. Os dados do host ficam em `~/.local/share/reflex`.
Com o `ufw` ligado, libere a porta 47800 (UDP e TCP).

## Fases

1. **Compilar no Linux.** O crate `windows` vai para
   `[target.'cfg(windows)'.dependencies]`; o que é só Windows fica em
   `platform/windows/`, e o Linux ganha `platform/linux/` com a mesma
   interface. O que ainda não existe no Linux responde com um erro claro
   ("ainda não disponível no Linux"), nunca finge que funcionou. Os testes
   puros rodam nas duas plataformas.
2. **Viewer no Linux.** Conectar numa máquina Windows: openh264 e sem perda
   para decodificar, a janela de vídeo pelos eventos do Aylis, a tabela de
   teclas, o clipboard de texto e imagem.
3. **Host no Linux.** Mutter + PipeWire, teclado e mouse pelo Mutter, o
   serviço do systemd e o agente na sessão do usuário, `--install`.
4. **Pacote.** O Publicar do Aylis gera o `.deb` do pacote `reflex-remoto`
   (`publish.linux.package`: `/opt/reflex-remoto`, o comando, o atalho no
   menu e os ícones; o `reflex` do Ubuntu é outro programa); a aba "Esta máquina → Ativar acesso" liga o serviço do
   usuário. No Windows, o Publicar faz o WSL compilar: o `pipewire` 0.10 não
   compila com o PipeWire 0.3.48 do Ubuntu 22.04 (o padrão do Aylis), então
   publique com `AYLIS_WSL_DISTRO` apontando para um Ubuntu com o PipeWire 1.x
   (`libpipewire-0.3-dev` e `libclang-dev` instalados). Compilado no Ubuntu
   26.04, o pacote pede a glibc 2.43: roda no 26.04 e mais novos.
5. **Tela bloqueada e de login.** Desbloquear e entrar pela senha, sem vídeo
   (ver "Tela bloqueada" acima).
6. **Depois.** Portal (outros ambientes), clipboard completo, arquivos, vídeo
   da tela de login (o `gnome-remote-desktop` do sistema), VAAPI, servidor sem
   monitor.

## Teclado no viewer

O protocolo manda a tecla **física** (scancode PC + estendida): com isso o
layout que vale é o da máquina remota (ABNT2, teclas mortas, atalhos). Quem o
dá é o `scancode` do `KeyEvent` do Aylis: no Windows já é o do PC (`0xE0__`
nas estendidas); no Linux, o do evdev, que o `keymap` traduz.

O teclado inteiro (Super, Alt+Tab, Alt+F4...) vai pelo `KeyboardCapture` do
Aylis nos dois sistemas; Ctrl+Alt+Del e Win+L ficam com o Windows daqui. No
Wayland é o *keyboard shortcuts inhibit*: o GNOME pergunta
"Permitir inibir atalhos" e, sem um `.desktop` do app, pergunta de novo a
cada abertura; Super+Esc devolve os atalhos ao GNOME.

## Registro

- **24/11/2026** — Aylis 0.10.0 pelo crates.io (o repositório é público). VM
  Ubuntu 26.04 com o Rust e os pacotes de desenvolvimento (PipeWire, D-Bus,
  clang, Wayland, os do Aylis).
- **24/11/2026 — fase 1 feita.** O Reflex compila e os testes passam no Linux
  (233) e no Windows (319). `platform/` tem `windows/` e `linux/` com os
  mesmos nomes de módulo; o que viaja entre as máquinas e não depende do
  sistema saiu dos módulos do Windows (`platform::clip`, `service_state`,
  `media::decode`, `media::caps`). O libavcodec, o DXGI e o D3D11 ficaram
  atrás de `cfg(windows)`; o relógio passou a ser o `Instant`. No Linux: o
  `--my-id` e a janela principal; os modos do lado controlado respondem que
  ainda não existem. A janela de vídeo mostra a imagem sem perda, mas ainda
  sem entrada nem H.264 (fase 2).
- **24/11/2026 — o caminho do host conferido na VM** (com a tela
  desbloqueada), por um script Python com o Gio, fora do Reflex:
  `RemoteDesktop.CreateSession` → `ScreenCast.CreateSession` com o
  `remote-desktop-session-id` → `RecordMonitor("", cursor-mode 2 = metadado)`
  → `Start` → `PipeWireStreamAdded` (nó do PipeWire; monitor `Virtual-1`,
  1920×1080). Um quadro lido do nó pelo `pipewiresrc` veio com a tela inteira,
  sem o cursor. `NotifyPointerMotionAbsolute` e `NotifyKeyboardKeycode`
  aceitos. **Nada aparece pedindo autorização**; o GNOME mostra o indicador de
  compartilhamento de tela na barra de cima enquanto a sessão existe (serve de
  aviso "sendo acessado").
- **24/11/2026 — a janela principal abre no Linux** (Wayland, OpenGL por
  software na VM). Detalhes: a opção "Escala do Windows" aparece com esse
  nome; o dock mostra um ícone genérico (falta o `.desktop` com o ícone).
- **24/11/2026 — Linux controlando Windows, entre as VMs.** O probe do Ubuntu
  na VM Windows: 1920×1080 sem perda, 17 quadros/s, tecla→tela 35 ms
  (mediana). A janela de vídeo do Linux mostra o Windows com o cursor remoto.
- **24/11/2026 — o lado controlado no Linux (fase 3) funcionando.** Mutter
  pelo zbus (`platform/linux/mutter.rs`), PipeWire com as áreas alteradas e o
  cursor no metadado (`media/pipewire.rs`; o metadado do cursor só vem se a
  faixa de tamanho pedida cobre a que o Mutter oferece), input pelo Mutter
  com a tabela de teclas (`keymap`), o agente pelo systemd do usuário
  (`install_linux.rs`). Do Windows: conectou como master, viu a tela do
  Ubuntu, a tecla Windows abriu a visão geral do GNOME e o arrasto moveu o
  cursor. Com a build de depuração o sem perda ficava em ~100 ms por quadro;
  a instalada é a otimizada.
- **24/11/2026 — mouse e teclado na janela de vídeo do Linux (fase 2).** Pelos
  eventos do Aylis (`on_pointer_*`, `on_wheel` no `FrameView`; `on_key_*` no
  form com `key_preview`) e o `scancode` físico do `KeyEvent`. Testado entre
  as VMs simulando quem usa o Ubuntu (mouse e teclado de verdade pelo
  Mutter): clicou na pesquisa do Windows, digitou "bloco", o Enter abriu o
  Bloco de Notas, e a tecla do "ç" do ABNT2 chegou como "ç".
- **24/11/2026 — a janela de vídeo do Linux com as APIs novas do Aylis.**
  O `KeyboardCapture` (o Super abriu o Iniciar do Windows remoto e não a
  visão geral do GNOME), a escala da janela (`form_scale`/`on_scale_change`),
  as travas (`lock_keys`, com o Scroll Lock), o cursor remoto como cursor
  daqui no "só o remoto" (`set_cursor_image`: o I-beam do Windows apareceu
  sobre o texto, sem cursor duplo) e a resolução "igual à janela" pelo
  `on_resize_end`. O monitor da janela o Wayland não diz: vale o principal.
  Não funcionou: ajustar a janela ao tamanho da tela remota (o
  `client_width`/`client_height` com a janela aberta não muda o tamanho no
  GNOME Wayland; passado à sessão do Aylis).
- **29/11/2026 — Aylis 0.12.1 pelo crates.io, conferido entre as VMs.** Do
  Ubuntu: a janela de vídeo agora fica do tamanho da tela remota (o GNOME a
  maximiza quando ela quase enche a tela; a imagem de 1920x1080 cabe com
  faixas dos lados), o Super abriu o Iniciar do Windows, o texto digitado
  chegou no Bloco de Notas, o Ctrl+Z também, e o cursor sobre o texto é o
  I-beam do Windows. Do Windows (`--probe`): a tecla Windows abriu a visão
  geral do GNOME, o Esc fechou e o arrasto moveu o cursor do Ubuntu. O GNOME
  pergunta pelos atalhos a cada abertura (o Reflex rodado sem instalar não
  tem `.desktop`).
- **29/11/2026 — Instalado como usuário comum.** O `.deb` do Publicar
  instalou em `/opt/reflex`, com o atalho no menu (e um na área de trabalho,
  copiado do menu e marcado como confiável); aberto pelo atalho, "Esta
  máquina → Ativar acesso" ligou o serviço do usuário e a aba mostrou o ID, o
  endereço e os usuários, e o "Compartilhar acesso" gerou o código. Faltavam
  duas coisas, feitas agora: o estado do serviço (o `is-active` diz
  "inactive" também para a unidade que não existe; vale o `LoadState`) e o
  canal de configuração no Linux (o socket Unix do agente: antes a aba não
  conseguia ler nada). Na VM Windows, o setup do NSIS instalou por usuário
  com o atalho na área de trabalho, e o "Ativar acesso" (com o UAC) pôs o
  serviço em `C:\Program Files\Reflex`, com as DLLs, o openh264 baixado e o
  firewall; o Reflex instalado no Ubuntu conectou nela.
- **29/11/2026 — Entrar pelo código de convite (protocolo 10).** O caminho do
  convite nunca tinha rodado de ponta a ponta e estava quebrado no host: o
  código conferido era o "de um futuro distante" (`current_code(u64::MAX/2)`)
  e não o da tela; o viewer cadastrado-por-chave e não cadastrado ficava
  esperando o host, e o host o `InviteStart` (agora o host pede com
  `Control::InviteNeeded` e o viewer sem código desiste com uma mensagem
  clara); a recusa se perdia no fechamento ("connection lost"); o código não
  era gasto no uso nem trocava depois de erros; e a confirmação local era um
  esboço que sempre recusava. Agora: "Compartilhar acesso" escolhe perguntar
  ou deixar entrar direto, o host pergunta numa janela (`reflex --confirmar`,
  aberta pelo agente na sessão do usuário; no Windows como o usuário logado),
  e a aba Conectar tem o campo do código. Conferido na VM Ubuntu com um viewer
  de identidade nova (`XDG_CONFIG_HOME` limpo) em `127.0.0.1`: com pergunta, a
  janela apareceu e o Permitir deixou entrar; sem pergunta, entrou direto; o
  código trocou depois de cada uso; sem código, a mensagem "esta máquina não
  tem o seu ID cadastrado…".
- **30/11/2026 — Tecla segurada e o nome do pacote.** Da VM Windows, o
  Mutter recusava ("Invalid key event") a repetição da tecla segurada: o
  Windows repete o aperto, e o Mutter não aceita apertar o que já está
  apertado nem soltar o que não está. O host agora só manda a mudança
  (conferido com `--probe --tap=0x2A --segurar`: 30 apertos do Shift, nenhuma
  recusa). E o atalho parou de abrir o Reflex: o Ubuntu tem no universe um
  pacote `reflex` (um vigia de arquivos, 0.3.1), e a atualização automática
  trocou o nosso 0.1.0 por ele. O pacote passou a se chamar `reflex-remoto`.
  A aba "Esta máquina" mostrava `claude-vm:47800` em vez do IP: resolver o
  próprio nome no Linux dá só o `127.0.1.1` do `/etc/hosts`. O host agora
  soma o IP da rota de saída (o `connect` de um UDP, que não manda nada), e o
  botão "Copiar" ao lado leva o endereço para quem vai conectar.
- **06/12/2026 — Desbloquear e entrar sem vídeo.** A sessão aberta antes do
  bloqueio **não** continua: o GNOME a fecha (sinal `Closed`) e a imagem
  ficava preta depois do desbloqueio; o host agora abre outra. Na VM Ubuntu,
  do PC: bloqueada, o viewer abriu "Reflex — senha", a senha errada deu
  "Senha incorreta." e a certa desbloqueou, com a imagem de volta. Depois,
  com a sessão encerrada (tela do GDM), o `reflex-login` atendeu, recusou a
  senha errada, e a certa abriu a sessão em 14 s; o `custom.conf` voltou sem
  o login automático, o agente do usuário assumiu a porta e o viewer
  reconectou sozinho. Enquanto um viewer espera na tela de login, o motor
  tenta abrir a captura a cada segundo; o aviso sai na 1ª falha e a cada 20
  (a lista de monitores, que avisava a cada tentativa, passou para debug).
- **22/12/2026 — Aylis 0.31.0 e uma janela de vídeo só.** O Windows deixou o
  código próprio do Win32 (mouse, roda, cursor, escala, tamanho, travas) e usa
  os eventos do Aylis, como o Linux; de próprio ficou o gancho de teclado. Os
  dois passaram a pedir o tamanho da janela já ao abrir, na resolução "igual à
  janela": no Linux o pedido saía depois do ajuste ao 1º quadro, com o tamanho
  que a tela remota já tinha.
- **30/12/2026 — Aylis 0.34.0 no lugar de código nosso.** Saíram o gancho de
  teclado do Windows (agora o `KeyboardCapture`, como no Linux), o pedido de
  administrador (`run_elevated_wait`), a leitura da CPU nos dois sistemas
  (`resource_usage`) e o crate `windows-service` (a ponte com o SCM é a do
  `aylis-platform-console`; ela avisa a troca de sessão, e o supervisor não
  espera mais os 2 s). Ficou nosso o que o do Aylis não cobre: a injeção e o
  clipboard do agente (que roda sem janela), a captura pela placa, o
  decodificador (AV1, 4:4:4 e o sem perda), a tela acesa (renovada, por causa
  da tela bloqueada) e a regra do firewall do serviço (o do Aylis libera o
  executável que está rodando).
- **31/12/2026 — Aylis 0.35.0 e o decode do Windows pelo FFmpeg dele.** O
  `aylis-media` abre o H.264, o HEVC e o AV1 com as nossas DLLs, na placa ou no
  processador (o AV1 no processador é novo: o `dav1d`), e o quadro chega já na
  imagem que a tela desenha. Pedimos o quadro em pixels: a textura desloca a
  cor do texto fino. O sem perda continua nosso, nos dois sistemas. A 0.35.0
  também traz, sem janela, a injeção, o clipboard inteiro e a captura: trocar
  as nossas fica para depois.
- **Pendente:** o H.264 no Linux (o openh264 pra Linux: decodificar no viewer
  e codificar no host — hoje só o sem perda), o clipboard (o GNOME não tem o
  *data-control* do Wayland: o do Aylis cai no X11), o vídeo da tela de
  login, a escala fracionária (não testada) e o ícone do
  `.desktop` (que também faria o GNOME lembrar a permissão dos atalhos).
