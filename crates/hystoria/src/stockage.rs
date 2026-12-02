use std::path::PathBuf;

pub struct ConfigPath(String);

impl ConfigPath {
    pub fn new(chemin: &str) -> Result<Self, String> {
        let propre = chemin.trim_matches('/');
        if propre
            .split(['/', '\\'])
            .any(|p| p == ".." || p.contains(':'))
        {
            return Err(format!("chemin refusé : {chemin}"));
        }
        Ok(Self(propre.to_string()))
    }
}


pub struct Stockage(PathBuf);

impl Stockage {
    fn chemin(&self, c: &ConfigPath) -> PathBuf {
        if c.0.is_empty() {
            self.0.clone()
        } else {
            self.0.join(&c.0)
        }
    }

    pub fn read(&self, c: &ConfigPath) -> std::io::Result<Vec<u8>> {
        std::fs::read(self.chemin(c))
    }

    pub fn write(&self, c: &ConfigPath, octets: &[u8]) -> std::io::Result<()> {
        let p = self.chemin(c);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let provisoire = p.with_extension("tmp");
        std::fs::write(&provisoire, octets)?;
        std::fs::rename(provisoire, p)
    }

}

pub trait Fichiers {
    fn data_files(&self) -> Stockage;
}

impl<T: mod_api::Host + ?Sized> Fichiers for T {
    fn data_files(&self) -> Stockage {
        Stockage(
            self.instance_dir()
                .join("sunrise-mod-data")
                .join("hystoria"),
        )
    }
}
