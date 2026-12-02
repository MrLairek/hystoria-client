#[path = "exe.rs"]
mod windows_exe;

use std::path::{Path, PathBuf};

fn main() {
    windows_exe::resources("hystoria");

    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let profil = out
        .ancestors()
        .find(|dossier| dossier.file_name().is_some_and(|nom| nom == "build"))
        .and_then(Path::parent)
        .expect("dossier du profil");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("package");
    let vers_hystoria = profil.join("sunrise-native-mods").join("hystoria");
    let _ = std::fs::remove_dir_all(&vers_hystoria);
    copier(&source, &vers_hystoria);
    println!("cargo:rerun-if-changed={}", source.display());
    let serveur = std::env::var_os("CARGO_FEATURE_SERVEUR").is_some();
    let prive = Path::new(env!("CARGO_MANIFEST_DIR")).join("serveur");
    if serveur {
        copier(&prive.join("data"), &vers_hystoria.join("data"));
        println!("cargo:rerun-if-changed={}", prive.display());
    }
    let fd = Path::new(env!("CARGO_MANIFEST_DIR")).join("../farmersdelight");
    let vers_fd = profil.join("sunrise-native-mods").join("farmersdelight");
    let _ = std::fs::remove_dir_all(&vers_fd);
    for sous in ["data", "assets"] {
        copier(&fd.join(sous), &vers_fd.join(sous));
        println!("cargo:rerun-if-changed={}", fd.join(sous).display());
    }
    let manifeste = std::fs::read_to_string(fd.join("sunrise-mod.toml"))
        .expect("manifeste de Farmer's Delight");
    let manifeste: String = manifeste
        .lines()
        .map(|l| {
            if l.starts_with("sunrise = ") {
                "sunrise = 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa'".to_string()
            } else if l.starts_with("mixins = ") {
                "mixins = 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb'".to_string()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(vers_fd.join("sunrise-mod.toml"), manifeste).expect("écriture du manifeste");
    std::fs::write(
        vers_fd.join("Cargo.toml"),
        "[package]\nname = 'farmersdelight'\nversion = '0.5.1'\n",
    )
    .expect("écriture du Cargo.toml");
    std::fs::create_dir_all(vers_fd.join("src")).expect("création du dossier src");
    std::fs::write(vers_fd.join("src/lib.rs"), "").expect("écriture de lib.rs");
    embarquer(profil, "voice_chat", "1.0.3", &["assets"]);
    embarquer(profil, "curios", "0.1.2", &["data", "assets"]);

    if serveur {
        let donnees = prive.join("donnees");
        lister(&donnees.join("pnj"), &out.join("pnj.rs"));
        lister(
            &donnees.join("conversations"),
            &out.join("conversations.rs"),
        );
        lister(&donnees.join("quetes"), &out.join("quetes.rs"));
    }
    let dossier_skins =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("package/assets/hystoria/textures/entity/pnj");
    let mut skins: Vec<String> = std::fs::read_dir(&dossier_skins)
        .map(|entrees| {
            entrees
                .filter_map(|entree| {
                    entree
                        .ok()?
                        .path()
                        .file_stem()
                        .map(|nom| nom.to_string_lossy().to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    skins.sort();
    std::fs::write(out.join("skins.rs"), format!("&{skins:?}"))
        .expect("écriture de la liste des skins");
    println!("cargo:rerun-if-changed={}", dossier_skins.display());
}

fn lister(dossier: &Path, sortie: &Path) {
    let mut fichiers: Vec<PathBuf> = std::fs::read_dir(dossier)
        .expect("lecture du dossier de données")
        .map(|entree| entree.unwrap().path())
        .filter(|chemin| chemin.extension().is_some_and(|ext| ext == "json"))
        .collect();
    fichiers.sort();
    let mut liste = String::from("&[\n");
    for fichier in &fichiers {
        let nom = fichier.file_stem().unwrap().to_string_lossy();
        liste.push_str(&format!(
            "    ({nom:?}, include_str!({:?})),\n",
            fichier.display().to_string()
        ));
    }
    liste.push_str("]\n");
    std::fs::write(sortie, liste).expect("écriture de la liste");
    println!("cargo:rerun-if-changed={}", dossier.display());
}

fn embarquer(profil: &Path, nom: &str, version: &str, dossiers: &[&str]) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(nom);
    let vers = profil.join("sunrise-native-mods").join(nom);
    let _ = std::fs::remove_dir_all(&vers);
    for sous in dossiers {
        copier(&source.join(sous), &vers.join(sous));
        println!("cargo:rerun-if-changed={}", source.join(sous).display());
    }
    let manifeste = std::fs::read_to_string(source.join("sunrise-mod.toml"))
        .unwrap_or_else(|e| panic!("manifeste de {nom} : {e}"));
    let mut garde = Vec::new();
    for l in manifeste.lines() {
        if l.starts_with("[[native.") {
            break;
        }
        garde.push(if l.starts_with("sunrise = ") {
            "sunrise = 'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa'".to_string()
        } else if l.starts_with("mixins = ") {
            "mixins = 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb'".to_string()
        } else {
            l.to_string()
        });
    }
    std::fs::write(vers.join("sunrise-mod.toml"), garde.join("\n")).expect("écriture du manifeste");
    std::fs::write(
        vers.join("Cargo.toml"),
        format!("[package]\nname = '{nom}'\nversion = '{version}'\n"),
    )
    .expect("écriture du Cargo.toml");
    std::fs::create_dir_all(vers.join("src")).expect("création du dossier src");
    std::fs::write(vers.join("src/lib.rs"), "").expect("écriture de lib.rs");
}

fn copier(de: &Path, vers: &Path) {
    std::fs::create_dir_all(vers).expect("création du dossier");
    for entree in std::fs::read_dir(de)
        .unwrap_or_else(|e| panic!("lecture du dossier {} : {e}", de.display()))
    {
        let entree = entree.unwrap();
        let cible = vers.join(entree.file_name());
        if entree.path().is_dir() {
            copier(&entree.path(), &cible);
        } else {
            std::fs::write(
                cible,
                std::fs::read(entree.path()).expect("lecture du fichier"),
            )
            .expect("copie du fichier");
        }
    }
}
