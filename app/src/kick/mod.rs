//! Kick entegrasyonları.
//!
//! RESMÎ:          `resmi` — api.kick.com / id.kick.com (canlı yayın listesi, kanal bilgisi).
//! RESMÎ OLMAYAN:  `resmi_olmayan` (yayın adresi, chatroom kimliği), `sohbet` (Centrifugo okuma).
//!                 Engellenirse aşılmaz.
//! YARDIMCI:       `hls` (kalite listesi ayrıştırma), `kimlik` (secret saklama).

pub mod hls;
pub mod izleyici;
pub mod kimlik;
pub mod oauth;
pub mod anonim;
pub mod resmi;
pub mod resmi_olmayan;
pub mod sohbet;
pub mod sohbet_kurali;
pub mod uclar;
pub mod web_oturum;
