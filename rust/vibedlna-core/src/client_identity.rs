//! Identidad de los clientes DLNA a partir del User-Agent y la IP remota.
//!
//! Réplica de `ClientIdentity.cs`: el reproductor de VibeDLNA se reconoce por
//! `VibeDLNA-Player/<versión> (<modelo>; <nombre>; id=<8 hex>)`; VLC y Kodi por
//! prefijo; cualquier otro cliente se nombra por su IP. Clase pura, sin red ni
//! disco, para poder probarla.

/// Tipo de cliente reconocido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClientKind {
    Unknown,
    VibeDlnaPlayer,
    Vlc,
    Kodi,
}

impl ClientKind {
    /// Nombre del tipo tal como se guarda en `reproductores.json` (paridad con
    /// el valor de `ClientKind.ToString()` de WinForms).
    pub fn wire(self) -> &'static str {
        match self {
            Self::Unknown => "Desconocido",
            Self::VibeDlnaPlayer => "VibeDlnaPlayer",
            Self::Vlc => "Vlc",
            Self::Kodi => "Kodi",
        }
    }
}

/// Quién hace una petición HTTP. `remote_address` es la IP tal como la ve el
/// servidor (sin puerto).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientIdentity {
    kind: ClientKind,
    remote_address: String,
    player_id: Option<String>,
    model: Option<String>,
    device_name: Option<String>,
    version: Option<String>,
}

impl ClientIdentity {
    /// Interpreta el `User-Agent`. Un UA vacío o desconocido da `Unknown`; el
    /// reconocimiento del Player es sensible a mayúsculas, como en WinForms.
    pub fn parse(user_agent: Option<&str>, remote_address: &str) -> Self {
        let agent = user_agent.unwrap_or_default().trim();
        let address = remote_address.to_string();

        if let Some(player) = parse_player(agent) {
            return Self {
                kind: ClientKind::VibeDlnaPlayer,
                remote_address: address,
                player_id: Some(player.id.to_ascii_lowercase()),
                model: null_if_blank(player.model),
                device_name: null_if_blank(player.name),
                version: null_if_blank(player.version),
            };
        }
        if let Some(version) = prefixed_token_ci(agent, "vlc/") {
            return Self {
                kind: ClientKind::Vlc,
                remote_address: address,
                player_id: None,
                model: None,
                device_name: None,
                version: Some(version),
            };
        }
        if let Some(version) = prefixed_token_ci(agent, "kodi/") {
            return Self {
                kind: ClientKind::Kodi,
                remote_address: address,
                player_id: None,
                model: None,
                device_name: None,
                version: Some(version),
            };
        }
        Self {
            kind: ClientKind::Unknown,
            remote_address: address,
            player_id: None,
            model: None,
            device_name: None,
            version: None,
        }
    }

    pub fn kind(&self) -> ClientKind {
        self.kind
    }

    pub fn remote_address(&self) -> &str {
        &self.remote_address
    }

    pub fn player_id(&self) -> Option<&str> {
        self.player_id.as_deref()
    }

    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }

    pub fn device_name(&self) -> Option<&str> {
        self.device_name.as_deref()
    }

    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    /// Nombre corto para el registro: «Hisense 65A6», «VLC», «Kodi» o la IP.
    pub fn name(&self) -> String {
        match self.kind {
            ClientKind::VibeDlnaPlayer => {
                first_non_empty(self.model.as_deref(), self.device_name.as_deref())
                    .unwrap_or("VibeDLNA Player")
                    .to_string()
            }
            ClientKind::Vlc => "VLC".to_string(),
            ClientKind::Kodi => "Kodi".to_string(),
            ClientKind::Unknown => self.remote_address.clone(),
        }
    }

    /// Nombre para la pantalla de Reproductores: «VibeDLNA Player · Hisense
    /// 65A6», «VLC 3.0.18» o «Reproductor en 192.168.1.52».
    pub fn display_name(&self) -> String {
        match self.kind {
            ClientKind::VibeDlnaPlayer => {
                match first_non_empty(self.model.as_deref(), self.device_name.as_deref()) {
                    Some(label) => format!("VibeDLNA Player · {label}"),
                    None => "VibeDLNA Player".to_string(),
                }
            }
            ClientKind::Vlc => match &self.version {
                Some(version) => format!("VLC {version}"),
                None => "VLC".to_string(),
            },
            ClientKind::Kodi => match &self.version {
                Some(version) => format!("Kodi {version}"),
                None => "Kodi".to_string(),
            },
            ClientKind::Unknown => format!("Reproductor en {}", self.remote_address),
        }
    }

    /// Identificador abreviado del Player: «4f1c…a92e».
    pub fn short_player_id(&self) -> Option<String> {
        let id = self.player_id.as_deref()?;
        (id.len() == 8).then(|| format!("{}…{}", &id[..4], &id[4..]))
    }

    /// Clave estable para agrupar: el id del Player o el tipo de cliente más
    /// la IP.
    pub fn key(&self) -> String {
        match &self.player_id {
            Some(id) => format!("player|{id}"),
            None => format!("{}|{}", self.kind.wire(), self.remote_address),
        }
    }
}

struct PlayerParts<'a> {
    version: &'a str,
    model: &'a str,
    name: &'a str,
    id: &'a str,
}

/// `^VibeDLNA-Player/(?<version>[^\s()]+)\s*\((?<model>[^;()]*);(?<name>[^;()]*);\s*id=(?<id>[0-9a-fA-F]{8})\)$`
fn parse_player(agent: &str) -> Option<PlayerParts<'_>> {
    let rest = agent.strip_prefix("VibeDLNA-Player/")?;
    let version_end = rest
        .char_indices()
        .find(|(_, character)| character.is_whitespace() || matches!(character, '(' | ')'))
        .map(|(index, _)| index)
        .unwrap_or(rest.len());
    if version_end == 0 {
        return None;
    }
    let version = &rest[..version_end];
    let mut tail = rest[version_end..].trim_start();
    tail = tail.strip_prefix('(')?;

    let model_end = first_delimiter(tail, ';')?;
    let model = &tail[..model_end];
    if model.contains(['(', ')']) {
        return None;
    }
    tail = &tail[model_end + 1..];

    let name_end = first_delimiter(tail, ';')?;
    let name = &tail[..name_end];
    if name.contains(['(', ')']) {
        return None;
    }
    tail = tail[name_end + 1..].trim_start();

    let id_and_end = tail.strip_prefix("id=")?;
    let close = id_and_end.strip_suffix(')')?;
    if close.len() != 8 || !close.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some(PlayerParts {
        version,
        model,
        name,
        id: close,
    })
}

fn first_delimiter(text: &str, delimiter: char) -> Option<usize> {
    text.find(delimiter)
}

/// Prefijo sin distinguir mayúsculas y versión `\S+` (VLC/Kodi).
fn prefixed_token_ci(agent: &str, prefix_lower: &str) -> Option<String> {
    let head_end = agent.len().min(prefix_lower.len());
    if !agent.is_char_boundary(head_end) {
        return None;
    }
    if agent[..head_end].to_lowercase() != prefix_lower {
        return None;
    }
    token_until_whitespace(&agent[head_end..])
}

fn token_until_whitespace(rest: &str) -> Option<String> {
    let end = rest
        .char_indices()
        .find(|(_, character)| character.is_whitespace())
        .map(|(index, _)| index)
        .unwrap_or(rest.len());
    (end > 0).then(|| rest[..end].to_string())
}

fn null_if_blank(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn first_non_empty<'a>(first: Option<&'a str>, second: Option<&'a str>) -> Option<&'a str> {
    first
        .filter(|value| !value.trim().is_empty())
        .or_else(|| second.filter(|value| !value.trim().is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_al_player_de_vibedlna() {
        let client = ClientIdentity::parse(
            Some("  VibeDLNA-Player/2.1.0 (Hisense 65A6; Living; id=4F1C0A92)  "),
            "192.168.1.34",
        );
        assert_eq!(client.kind(), ClientKind::VibeDlnaPlayer);
        assert_eq!(client.remote_address(), "192.168.1.34");
        assert_eq!(client.player_id(), Some("4f1c0a92"));
        assert_eq!(client.model(), Some("Hisense 65A6"));
        assert_eq!(client.device_name(), Some("Living"));
        assert_eq!(client.version(), Some("2.1.0"));
        assert_eq!(client.name(), "Hisense 65A6");
        assert_eq!(client.display_name(), "VibeDLNA Player · Hisense 65A6");
        assert_eq!(client.short_player_id().as_deref(), Some("4f1c…0a92"));
        assert_eq!(client.key(), "player|4f1c0a92");
    }

    #[test]
    fn player_sin_modelo_usa_nombre_o_generico() {
        let device = ClientIdentity::parse(
            Some("VibeDLNA-Player/1.0 (;Salón; id=00abcdef)"),
            "10.0.0.2",
        );
        assert_eq!(device.name(), "Salón");
        assert_eq!(device.display_name(), "VibeDLNA Player · Salón");
        assert_eq!(device.model(), None);
        assert_eq!(device.device_name(), Some("Salón"));

        let generic =
            ClientIdentity::parse(Some("VibeDLNA-Player/1.0 (; ; id=00abcdef)"), "10.0.0.2");
        assert_eq!(generic.name(), "VibeDLNA Player");
        assert_eq!(generic.display_name(), "VibeDLNA Player");
        assert_eq!(generic.model(), None);
        assert_eq!(generic.device_name(), None);
    }

    #[test]
    fn player_exige_formato_exacto_de_id_y_cierre() {
        for invalid in [
            "VibeDLNA-Player/1.0 (TV; Living; id=1234567)",
            "VibeDLNA-Player/1.0 (TV; Living; id=123456789)",
            "VibeDLNA-Player/1.0 (TV; Living; id=zzzzzzzz)",
            "VibeDLNA-Player/1.0 (TV; Living; id=12345678) extra",
            "VibeDLNA-Player/1.0 (TV; Living; id=12345678",
            "vibedlna-player/1.0 (TV; Living; id=12345678)",
            "VibeDLNA-Player/ (TV; Living; id=12345678)",
            "VibeDLNA-Player/1.0 (TV; Living; 12345678)",
            "VibeDLNA-Player/1.0 (TV(x); Living; id=12345678)",
            "VibeDLNA-Player/1.0 (TV; Living; id=12345678) trailing",
        ] {
            let client = ClientIdentity::parse(Some(invalid), "10.0.0.9");
            assert_eq!(client.kind(), ClientKind::Unknown, "{invalid}");
            assert_eq!(client.name(), "10.0.0.9");
        }
    }

    #[test]
    fn reconoce_vlc_y_kodi_sin_distinguir_mayusculas() {
        let vlc = ClientIdentity::parse(Some("VLC/3.0.18 LibVLC/3.0.18"), "192.168.1.52");
        assert_eq!(vlc.kind(), ClientKind::Vlc);
        assert_eq!(vlc.version(), Some("3.0.18"));
        assert_eq!(vlc.name(), "VLC");
        assert_eq!(vlc.display_name(), "VLC 3.0.18");
        assert_eq!(vlc.key(), "Vlc|192.168.1.52");
        assert_eq!(vlc.player_id(), None);

        let vlc_lower = ClientIdentity::parse(Some("vlc/3.0.20"), "192.168.1.53");
        assert_eq!(vlc_lower.kind(), ClientKind::Vlc);
        assert_eq!(vlc_lower.display_name(), "VLC 3.0.20");

        let kodi = ClientIdentity::parse(
            Some("Kodi/20.5 (Windows NT 10.0; Win64; x64) App_Bitness/64"),
            "192.168.1.54",
        );
        assert_eq!(kodi.kind(), ClientKind::Kodi);
        assert_eq!(kodi.version(), Some("20.5"));
        assert_eq!(kodi.name(), "Kodi");
        assert_eq!(kodi.display_name(), "Kodi 20.5");
        assert_eq!(kodi.key(), "Kodi|192.168.1.54");

        let kodi_lower = ClientIdentity::parse(Some("kodi/21.0"), "192.168.1.55");
        assert_eq!(kodi_lower.kind(), ClientKind::Kodi);
        assert_eq!(kodi_lower.version(), Some("21.0"));
    }

    #[test]
    fn cliente_desconocido_se_nombra_por_su_ip() {
        let client = ClientIdentity::parse(Some("Mozilla/5.0"), "192.168.1.80");
        assert_eq!(client.kind(), ClientKind::Unknown);
        assert_eq!(client.name(), "192.168.1.80");
        assert_eq!(client.display_name(), "Reproductor en 192.168.1.80");
        assert_eq!(client.key(), "Desconocido|192.168.1.80");
        assert_eq!(client.player_id(), None);
        assert_eq!(client.short_player_id(), None);

        let empty = ClientIdentity::parse(Some("   "), "192.168.1.81");
        assert_eq!(empty.kind(), ClientKind::Unknown);
        let none = ClientIdentity::parse(None, "192.168.1.81");
        assert_eq!(none, empty);
    }
}
