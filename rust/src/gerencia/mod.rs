//! O gerenciamento (docs/gerenciamento.md): um gerenciador opcional na rede
//! local que decide quem acessa quais máquinas, com que nível e em que
//! horário. Quem não usa não vê diferença.
//!
//! | Módulo | O que é |
//! |---|---|
//! | [`proto`] | as mensagens com o gerenciador (porta 47900) |
//! | [`base`] | os dados do gerenciador: máquinas, pessoas, regras, log (puro) |
//! | [`servidor`] | o gerenciador na rede |
//! | [`cliente`] | entrar, o elo, os contatos e os pedidos do gerente |
//! | [`maquina`] | no serviço desta máquina: o elo, o gerenciador daqui e os pedidos da tela |
//! | [`host`] | no host: os grupos do domínio da política e o vigia do horário |
//! | [`confianca`] | no viewer: o gerenciador conhecido (endereço e chave) |
//! | [`tela`] | os textos, as listas e as idas ao serviço das telas do gerenciamento |
//!
//! O que a máquina gerenciada guarda (a política, a senha de saída) fica no
//! store dela, em [`crate::auth::gerencia`].

pub mod base;
pub mod cliente;
pub mod confianca;
pub mod host;
pub mod maquina;
pub mod proto;
pub mod servidor;
pub mod tela;
