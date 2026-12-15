//! Yerel veritabanı: %APPDATA%\RustKicket\rustkicket.db (SQLite).
//! Yalnızca bu bilgisayarda tutulur; hiçbir yere gönderilmez.

use rusqlite::{params, Connection};
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Favori {
    pub slug: String,
    pub yayinci_id: u64,
    pub avatar: Option<String>,
    /// Listenin başına sabitlendi
    pub sabit: bool,
}

pub struct Veritabani {
    baglanti: Connection,
}

/// Kanalı ekle; zaten varsa bilinen yayıncı kimliği/resmi boş değerle ezilmeden güncelle
const KANAL_YAZ: &str = "INSERT INTO takip (hesap, slug, yayinci_id, avatar) VALUES (?1, ?2, ?3, ?4)
     ON CONFLICT(hesap, slug) DO UPDATE SET
         yayinci_id = CASE WHEN excluded.yayinci_id > 0 THEN excluded.yayinci_id ELSE takip.yayinci_id END,
         avatar = COALESCE(excluded.avatar, takip.avatar)";

impl Veritabani {
    pub fn ac(yol: &Path) -> rusqlite::Result<Veritabani> {
        if let Some(k) = yol.parent() {
            let _ = std::fs::create_dir_all(k);
        }
        Self::hazirla(Connection::open(yol)?)
    }

    #[cfg(test)]
    pub fn bellekte() -> rusqlite::Result<Veritabani> {
        Self::hazirla(Connection::open_in_memory()?)
    }

    fn hazirla(baglanti: Connection) -> rusqlite::Result<Veritabani> {
        // İkinci bir pencere aynı anda yazarsa hemen hata vermesin
        let _ = baglanti.busy_timeout(std::time::Duration::from_secs(2));
        baglanti.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             CREATE TABLE IF NOT EXISTS takip (
                 hesap       TEXT NOT NULL DEFAULT '',
                 slug        TEXT NOT NULL,
                 yayinci_id  INTEGER NOT NULL DEFAULT 0,
                 avatar      TEXT,
                 eklendi     INTEGER NOT NULL DEFAULT (strftime('%s','now')),
                 PRIMARY KEY (hesap, slug)
             );",
        )?;
        // Sabitleme sütunu (sonradan eklendi)
        let sabit_var: bool =
            baglanti.query_row("SELECT count(*) FROM pragma_table_info('takip') WHERE name='sabit'", [], |r| r.get::<_, i64>(0)).map(|n| n > 0)?;
        if !sabit_var {
            baglanti.execute_batch("ALTER TABLE takip ADD COLUMN sabit INTEGER NOT NULL DEFAULT 0;")?;
        }
        // Eski sürümlerin hesapsız "favoriler" tablosunu bu bilgisayarın listesine ('' hesabı) taşı
        let eski_var: bool =
            baglanti.query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name='favoriler'", [], |r| r.get::<_, i64>(0)).map(|n| n > 0)?;
        if eski_var {
            baglanti.execute_batch(
                "INSERT OR IGNORE INTO takip (hesap, slug, yayinci_id, avatar, eklendi)
                     SELECT '', slug, yayinci_id, avatar, eklendi FROM favoriler;
                 DROP TABLE favoriler;",
            )?;
        }
        Ok(Veritabani { baglanti })
    }

    /// Bir hesabın takip listesi (hesap: Kick kullanıcı kimliği; '' = oturum açılmamışken bu bilgisayarın listesi)
    pub fn favoriler(&self, hesap: &str) -> rusqlite::Result<Vec<Favori>> {
        let mut s = self.baglanti.prepare("SELECT slug, yayinci_id, avatar, sabit FROM takip WHERE hesap = ?1 ORDER BY eklendi, slug")?;
        let satirlar = s.query_map(params![hesap], |r| {
            Ok(Favori { slug: r.get(0)?, yayinci_id: r.get::<_, i64>(1)? as u64, avatar: r.get(2)?, sabit: r.get::<_, i64>(3)? != 0 })
        })?;
        satirlar.collect()
    }

    pub fn favori_ekle(&self, hesap: &str, f: &Favori) -> rusqlite::Result<()> {
        self.baglanti.execute(KANAL_YAZ, params![hesap, f.slug, f.yayinci_id as i64, f.avatar])?;
        Ok(())
    }

    /// Hesabın listesini Kick'teki takip listesiyle EŞİTLE (tek işlemde): yeni kanallar eklenir, Kick'te artık
    /// takip edilmeyenler silinir; kalanların sabitleme ve profil resmi korunur. Silinen satır sayısını döndürür.
    /// Not: bu tablo yalnızca Kick'teki takiplerin yerel kopyasıdır (açılışta liste hemen görünsün diye).
    pub fn listeyi_esitle(&mut self, hesap: &str, liste: &[Favori]) -> rusqlite::Result<usize> {
        let tx = self.baglanti.transaction()?;
        let silinen;
        {
            let mut s = tx.prepare(KANAL_YAZ)?;
            for f in liste {
                s.execute(params![hesap, f.slug, f.yayinci_id as i64, f.avatar])?;
            }
            let mevcut: Vec<String> =
                tx.prepare("SELECT slug FROM takip WHERE hesap = ?1")?.query_map(params![hesap], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            let mut sil = tx.prepare("DELETE FROM takip WHERE hesap = ?1 AND slug = ?2")?;
            let mut n = 0;
            for slug in mevcut.iter().filter(|s| !liste.iter().any(|f| &f.slug == *s)) {
                n += sil.execute(params![hesap, slug])?;
            }
            silinen = n;
        }
        tx.commit()?;
        Ok(silinen)
    }

    /// Avatar gibi bilgileri tüm hesaplardaki aynı kanala uygula (yeni satır eklemez)
    pub fn avatar_guncelle(&self, slug: &str, avatar: &str) -> rusqlite::Result<()> {
        self.baglanti.execute("UPDATE takip SET avatar = ?2 WHERE slug = ?1", params![slug, avatar])?;
        Ok(())
    }

    pub fn sabitle(&self, hesap: &str, slug: &str, sabit: bool) -> rusqlite::Result<()> {
        self.baglanti.execute("UPDATE takip SET sabit = ?3 WHERE hesap = ?1 AND slug = ?2", params![hesap, slug, sabit as i64])?;
        Ok(())
    }

    pub fn favori_sil(&self, hesap: &str, slug: &str) -> rusqlite::Result<()> {
        self.baglanti.execute("DELETE FROM takip WHERE hesap = ?1 AND slug = ?2", params![hesap, slug])?;
        Ok(())
    }

    /// Bir hesabın takip listesi kopyasını tamamen sil (çıkışta / hesap kaldırılınca). Silinen satır sayısı.
    pub fn hesabi_sil(&self, hesap: &str) -> rusqlite::Result<usize> {
        self.baglanti.execute("DELETE FROM takip WHERE hesap = ?1", params![hesap])
    }

    /// Kayıtlı hesaplar dışındaki tüm satırları sil: çıkış yapılmış/kaldırılmış eski hesapların ve oturumsuz ('')
    /// eski listelerin artıkları (`tut`: bu bilgisayarda hâlâ kayıtlı hesapların kimlikleri). Silinen satır sayısı.
    pub fn kayitsiz_hesaplari_sil(&mut self, tut: &[String]) -> rusqlite::Result<usize> {
        let tx = self.baglanti.transaction()?;
        let hesaplar: Vec<String> = tx.prepare("SELECT DISTINCT hesap FROM takip")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        let mut n = 0;
        for h in hesaplar.iter().filter(|h| !tut.contains(h)) {
            n += tx.execute("DELETE FROM takip WHERE hesap = ?1", params![h])?;
        }
        tx.commit()?;
        Ok(n)
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn favori_islemleri() {
        let db = Veritabani::bellekte().unwrap();
        db.favori_ekle("", &Favori { slug: "a".into(), yayinci_id: 5, avatar: None, sabit: false }).unwrap();
        db.favori_ekle("", &Favori { slug: "b".into(), yayinci_id: 0, avatar: Some("x".into()), sabit: false }).unwrap();
        // Güncelleme: kimlik 0 ise eskisi korunur, avatar eklenir
        db.favori_ekle("", &Favori { slug: "a".into(), yayinci_id: 0, avatar: Some("av".into()), sabit: false }).unwrap();
        let f = db.favoriler("").unwrap();
        assert_eq!(f.len(), 2);
        assert_eq!(f[0], Favori { slug: "a".into(), yayinci_id: 5, avatar: Some("av".into()), sabit: false });
        db.favori_sil("", "a").unwrap();
        assert_eq!(db.favoriler("").unwrap().len(), 1);
        // Kick listesiyle eşitleme tek işlemde: 300 kanal eklenir, listede olmayan "b" silinir
        let mut db = db;
        let toplu: Vec<Favori> = (0..300).map(|i| Favori { slug: format!("k{i}"), yayinci_id: i, avatar: None, sabit: false }).collect();
        assert_eq!(db.listeyi_esitle("", &toplu).unwrap(), 1);
        assert_eq!(db.favoriler("").unwrap().len(), 300);
    }

    #[test]
    fn esitleme_sabit_ve_resmi_korur() {
        let mut db = Veritabani::bellekte().unwrap();
        db.favori_ekle("1", &Favori { slug: "a".into(), yayinci_id: 5, avatar: Some("av".into()), sabit: false }).unwrap();
        db.favori_ekle("1", &Favori { slug: "eski".into(), yayinci_id: 6, avatar: None, sabit: false }).unwrap();
        db.favori_ekle("2", &Favori { slug: "baska".into(), yayinci_id: 7, avatar: None, sabit: false }).unwrap();
        db.sabitle("1", "a", true).unwrap();
        let kick = vec![
            Favori { slug: "a".into(), yayinci_id: 5, avatar: None, sabit: false },
            Favori { slug: "yeni".into(), yayinci_id: 8, avatar: None, sabit: false },
        ];
        assert_eq!(db.listeyi_esitle("1", &kick).unwrap(), 1);
        let f = db.favoriler("1").unwrap();
        assert_eq!(f.iter().map(|f| f.slug.as_str()).collect::<Vec<_>>(), ["a", "yeni"]);
        assert!(f[0].sabit && f[0].avatar.as_deref() == Some("av"));
        // Başka hesabın listesine dokunulmaz
        assert_eq!(db.favoriler("2").unwrap().len(), 1);
    }

    #[test]
    fn hesaplar_ayri() {
        let db = Veritabani::bellekte().unwrap();
        db.favori_ekle("111", &Favori { slug: "eray".into(), yayinci_id: 1, avatar: None, sabit: false }).unwrap();
        db.favori_ekle("222", &Favori { slug: "jahrein".into(), yayinci_id: 2, avatar: None, sabit: false }).unwrap();
        assert_eq!(db.favoriler("111").unwrap().len(), 1);
        assert_eq!(db.favoriler("222").unwrap()[0].slug, "jahrein");
        assert!(db.favoriler("").unwrap().is_empty());
        db.favori_ekle("222", &Favori { slug: "eray".into(), yayinci_id: 1, avatar: None, sabit: false }).unwrap();
        db.avatar_guncelle("eray", "x").unwrap();
        db.sabitle("111", "eray", true).unwrap();
        assert!(db.favoriler("111").unwrap()[0].sabit);
        assert!(!db.favoriler("222").unwrap().iter().find(|f| f.slug == "eray").unwrap().sabit);
        assert_eq!(db.favoriler("111").unwrap()[0].avatar.as_deref(), Some("x"));
    }

    #[test]
    fn cikista_hesap_kayitlari_silinir() {
        let mut db = Veritabani::bellekte().unwrap();
        let f = |s: &str| Favori { slug: s.into(), yayinci_id: 1, avatar: None, sabit: false };
        db.favori_ekle("111", &f("jahrein")).unwrap();
        db.favori_ekle("111", &f("chips")).unwrap();
        db.favori_ekle("222", &f("purplebixi")).unwrap();
        db.favori_ekle("", &f("imorr")).unwrap();
        db.favori_ekle("ad:eski", &f("ilkerfirat")).unwrap();
        // Çıkış: yalnızca o hesabın kopyası gider
        assert_eq!(db.hesabi_sil("111").unwrap(), 2);
        assert!(db.favoriler("111").unwrap().is_empty());
        assert_eq!(db.favoriler("222").unwrap().len(), 1);
        // Kayıtlı hesaplar dışındaki artıklar ('' ve eski hesaplar) temizlenir, kayıtlı hesaba dokunulmaz
        assert_eq!(db.kayitsiz_hesaplari_sil(&["222".to_string()]).unwrap(), 2);
        assert!(db.favoriler("").unwrap().is_empty());
        assert!(db.favoriler("ad:eski").unwrap().is_empty());
        assert_eq!(db.favoriler("222").unwrap()[0].slug, "purplebixi");
        // Hiç kayıtlı hesap yoksa tablo boşalır
        assert_eq!(db.kayitsiz_hesaplari_sil(&[]).unwrap(), 1);
    }

    #[test]
    fn eski_tablodan_tasima() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE favoriler (slug TEXT PRIMARY KEY, yayinci_id INTEGER NOT NULL DEFAULT 0, avatar TEXT, eklendi INTEGER NOT NULL DEFAULT 0); INSERT INTO favoriler (slug, yayinci_id) VALUES ('xqc', 9);").unwrap();
        let db = Veritabani::hazirla(c).unwrap();
        assert_eq!(db.favoriler("").unwrap()[0].slug, "xqc");
    }
}
