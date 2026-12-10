//! Os modelos da GPO (ADMX e ADML) da conta do domínio, que o administrador
//! carrega no Editor de Política de Grupo: `reflex --politicas <pasta>` grava
//! `reflex.admx`, `pt-BR\reflex.adml` e `en-US\reflex.adml`. A política vai
//! para `HKLM\SOFTWARE\Policies\Reflex\Dominio`, que o
//! `platform::negociar::politica` lê a cada conexão.

use std::path::{Path, PathBuf};

pub const ADMX: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<policyDefinitions xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" revision="1.0" schemaVersion="1.0" xmlns="http://schemas.microsoft.com/GroupPolicy/2006/07/PolicyDefinitions">
  <policyNamespaces>
    <target prefix="reflex" namespace="ERust.Policies.Reflex" />
  </policyNamespaces>
  <resources minRequiredRevision="1.0" />
  <supportedOn>
    <definitions>
      <definition name="SUPPORTED_Reflex" displayName="$(string.SUPPORTED_Reflex)" />
    </definitions>
  </supportedOn>
  <categories>
    <category name="Reflex" displayName="$(string.Reflex)" />
  </categories>
  <policies>
    <policy name="AcessoDominio" class="Machine" displayName="$(string.AcessoDominio)" explainText="$(string.AcessoDominio_Explain)" presentation="$(presentation.AcessoDominio)" key="Software\Policies\Reflex\Dominio" valueName="Ativo">
      <parentCategory ref="Reflex" />
      <supportedOn ref="SUPPORTED_Reflex" />
      <enabledValue>
        <decimal value="1" />
      </enabledValue>
      <disabledValue>
        <decimal value="0" />
      </disabledValue>
      <elements>
        <list id="Ver" key="Software\Policies\Reflex\Dominio\Ver" valuePrefix="" />
        <list id="ControleTotal" key="Software\Policies\Reflex\Dominio\ControleTotal" valuePrefix="" />
        <list id="Master" key="Software\Policies\Reflex\Dominio\Master" valuePrefix="" />
        <boolean id="PedirConfirmacao" valueName="PedirConfirmacao">
          <trueValue>
            <decimal value="1" />
          </trueValue>
          <falseValue>
            <decimal value="0" />
          </falseValue>
        </boolean>
        <boolean id="SomenteKerberos" valueName="SomenteKerberos">
          <trueValue>
            <decimal value="1" />
          </trueValue>
          <falseValue>
            <decimal value="0" />
          </falseValue>
        </boolean>
        <boolean id="ExigirDominio" valueName="ExigirDominio">
          <trueValue>
            <decimal value="1" />
          </trueValue>
          <falseValue>
            <decimal value="0" />
          </falseValue>
        </boolean>
      </elements>
    </policy>
  </policies>
</policyDefinitions>
"#;

pub const ADML_PT_BR: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<policyDefinitionResources xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" revision="1.0" schemaVersion="1.0" xmlns="http://schemas.microsoft.com/GroupPolicy/2006/07/PolicyDefinitions">
  <displayName>Reflex</displayName>
  <description>Políticas do Reflex (acesso remoto).</description>
  <resources>
    <stringTable>
      <string id="Reflex">Reflex (acesso remoto)</string>
      <string id="SUPPORTED_Reflex">Reflex com o protocolo 12 ou mais novo</string>
      <string id="AcessoDominio">Acesso pela conta do domínio</string>
      <string id="AcessoDominio_Explain">Define quem do domínio pode acessar esta máquina pelo Reflex, e com que nível.

Quem conecta prova a conta pelo Kerberos (o login do Windows: num computador do domínio, sem digitar senha). A máquina confere os grupos da conta e dá o nível do maior grupo em que ela está:
- Só ver: vê a tela.
- Controle total: teclado, mouse, clipboard e arquivos.
- Master: tudo, inclusive administrar o Reflex desta máquina (e sem confirmação).

Um item por linha: o grupo (ou o usuário) como EMPRESA\Suporte, suporte@empresa.local ou o SID (S-1-5-21-...). Grupos dentro de grupos valem.

Pedir confirmação: alguém na máquina clica Permitir antes (menos para os master).
Somente Kerberos: recusa o NTLM (recomendado).
Somente a conta do domínio: os IDs cadastrados e o código de convite deixam de valer nesta máquina.

Habilitada sem nenhum grupo, ou desabilitada: ninguém entra pela conta do domínio (os IDs cadastrados e o convite continuam valendo). A mudança vale na próxima conexão, sem reiniciar o Reflex.</string>
    </stringTable>
    <presentationTable>
      <presentation id="AcessoDominio">
        <listBox refId="Ver">Grupos que só veem a tela:</listBox>
        <listBox refId="ControleTotal">Grupos com controle total:</listBox>
        <listBox refId="Master">Grupos master (tudo, inclusive administrar):</listBox>
        <checkBox refId="PedirConfirmacao" defaultChecked="false">Pedir confirmação a quem está na máquina</checkBox>
        <checkBox refId="SomenteKerberos" defaultChecked="true">Somente Kerberos (recusar o NTLM)</checkBox>
        <checkBox refId="ExigirDominio" defaultChecked="false">Somente a conta do domínio (desliga os IDs cadastrados e o convite)</checkBox>
      </presentation>
    </presentationTable>
  </resources>
</policyDefinitionResources>
"#;

pub const ADML_EN_US: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<policyDefinitionResources xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" revision="1.0" schemaVersion="1.0" xmlns="http://schemas.microsoft.com/GroupPolicy/2006/07/PolicyDefinitions">
  <displayName>Reflex</displayName>
  <description>Reflex (remote access) policies.</description>
  <resources>
    <stringTable>
      <string id="Reflex">Reflex (remote access)</string>
      <string id="SUPPORTED_Reflex">Reflex with protocol 12 or newer</string>
      <string id="AcessoDominio">Access with the domain account</string>
      <string id="AcessoDominio_Explain">Sets who in the domain may access this machine with Reflex, and at which level.

The person connecting proves the account with Kerberos (the Windows logon: on a domain computer, no password is typed). The machine checks the account's groups and grants the level of the highest group it is in:
- View only: sees the screen.
- Full control: keyboard, mouse, clipboard and files.
- Master: everything, including administering Reflex on this machine (and without confirmation).

One item per line: the group (or user) as COMPANY\Support, support@company.local or the SID (S-1-5-21-...). Nested groups count.

Ask for confirmation: someone at the machine clicks Allow first (except for masters).
Kerberos only: refuses NTLM (recommended).
Domain account only: registered IDs and the invite code stop working on this machine.

Enabled without any group, or disabled: nobody enters with the domain account (registered IDs and the invite keep working). Changes apply on the next connection, without restarting Reflex.</string>
    </stringTable>
    <presentationTable>
      <presentation id="AcessoDominio">
        <listBox refId="Ver">Groups that only view the screen:</listBox>
        <listBox refId="ControleTotal">Groups with full control:</listBox>
        <listBox refId="Master">Master groups (everything, including administration):</listBox>
        <checkBox refId="PedirConfirmacao" defaultChecked="false">Ask the person at the machine for confirmation</checkBox>
        <checkBox refId="SomenteKerberos" defaultChecked="true">Kerberos only (refuse NTLM)</checkBox>
        <checkBox refId="ExigirDominio" defaultChecked="false">Domain account only (disables registered IDs and the invite)</checkBox>
      </presentation>
    </presentationTable>
  </resources>
</policyDefinitionResources>
"#;

/// Os arquivos, no lugar que o Editor de Política de Grupo espera (relativo à
/// pasta `PolicyDefinitions`).
pub fn arquivos() -> [(&'static str, &'static str); 3] {
    [("reflex.admx", ADMX), ("pt-BR/reflex.adml", ADML_PT_BR), ("en-US/reflex.adml", ADML_EN_US)]
}

/// Grava os modelos em `pasta` (a `PolicyDefinitions` local, a do Central
/// Store, ou outra para copiar depois).
pub fn gravar(pasta: &Path) -> Result<Vec<PathBuf>, String> {
    let mut gravados = Vec::new();
    for (nome, texto) in arquivos() {
        let caminho = pasta.join(nome);
        if let Some(p) = caminho.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        std::fs::write(&caminho, texto).map_err(|e| format!("{}: {e}", caminho.display()))?;
        gravados.push(caminho);
    }
    Ok(gravados)
}

/// `reflex --politicas [pasta]` (padrão: a pasta atual).
pub fn run(args: &[String]) -> Result<(), String> {
    let pasta = args.first().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    for caminho in gravar(&pasta)? {
        println!("{}", caminho.display());
    }
    println!(
        "Copie para %SystemRoot%\\PolicyDefinitions (ou para o Central Store do domínio) e configure em\n\
         Configuração do Computador → Modelos Administrativos → Reflex → Acesso pela conta do domínio."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Os valores de `atributo="…"` no texto, na ordem.
    fn valores(texto: &str, atributo: &str) -> Vec<String> {
        let chave = format!("{atributo}=\"");
        texto.split(&chave).skip(1).filter_map(|r| r.split('"').next()).map(str::to_string).collect()
    }

    #[test]
    fn every_admx_element_has_a_control_in_each_language() {
        let mut ids = valores(ADMX, " id");
        ids.sort();
        assert_eq!(ids.len(), 6);
        for adml in [ADML_PT_BR, ADML_EN_US] {
            let mut refs = valores(adml, "refId");
            refs.sort();
            assert_eq!(refs, ids);
        }
    }

    #[test]
    fn every_string_the_admx_uses_exists_in_each_language() {
        let usadas: Vec<String> = ADMX.split("$(string.").skip(1).filter_map(|r| r.split(')').next()).map(str::to_string).collect();
        assert_eq!(usadas.len(), 4);
        for adml in [ADML_PT_BR, ADML_EN_US] {
            let ids = valores(adml, "string id");
            for u in &usadas {
                assert!(ids.contains(u), "falta {u}");
            }
            assert!(adml.contains("<presentation id=\"AcessoDominio\">"));
        }
    }

    #[test]
    fn the_policy_writes_where_the_host_reads() {
        // O que `platform::negociar::politica` lê (Windows).
        for chave in [r#"key="Software\Policies\Reflex\Dominio""#, r#"Dominio\Ver""#, r#"Dominio\ControleTotal""#, r#"Dominio\Master""#] {
            assert!(ADMX.contains(chave), "{chave}");
        }
        for valor in ["Ativo", "PedirConfirmacao", "SomenteKerberos", "ExigirDominio"] {
            assert!(ADMX.contains(&format!("valueName=\"{valor}\"")), "{valor}");
        }
    }

    #[test]
    fn templates_are_balanced_xml() {
        for (nome, texto) in arquivos() {
            for tag in ["policyDefinitions", "policyDefinitionResources", "elements", "stringTable", "presentationTable", "boolean", "string"] {
                let abre = texto.matches(&format!("<{tag}>")).count() + texto.matches(&format!("<{tag} ")).count();
                let fecha = texto.matches(&format!("</{tag}>")).count();
                assert_eq!(abre, fecha, "{nome}: <{tag}>");
            }
        }
    }

    #[test]
    fn writes_the_three_files_in_place() {
        let pasta = std::env::temp_dir().join(format!("reflex-politicas-{}", std::process::id()));
        let gravados = gravar(&pasta).unwrap();
        assert_eq!(gravados.len(), 3);
        assert!(pasta.join("pt-BR").join("reflex.adml").exists() && pasta.join("en-US").join("reflex.adml").exists());
        assert_eq!(std::fs::read_to_string(pasta.join("reflex.admx")).unwrap(), ADMX);
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
