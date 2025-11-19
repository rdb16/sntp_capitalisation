# SNTP Capitalisation

Site web corporatif pour SNTP Capitalisation, cabinet de conseil en informatique spécialisé dans les solutions technologiques avancées.

## 🚀 Technologies

- **Rust** - Langage de programmation
- **Axum** - Framework web moderne et performant
- **SQLx** - Client PostgreSQL asynchrone
- **Askama** - Moteur de templates type-safe
- **Tokio** - Runtime asynchrone
- **PostgreSQL** - Base de données

## 🎯 Domaines d'expertise

- **MedTech** : Solutions informatiques pour le secteur de la santé
- **Big Data** : Architecture et analyse de données massives
- **Facturation Électronique** : Systèmes conformes aux normes internationales

## 📋 Prérequis

- Rust 1.70+ ([installer Rust](https://www.rust-lang.org/tools/install))
- PostgreSQL 14+ ([installer PostgreSQL](https://www.postgresql.org/download/))

## ⚙️ Installation

1. Cloner le repository :
```bash
git clone https://github.com/rdb16/sntp_capitalisation.git
cd sntp_capitalisation
```

2. Créer la base de données PostgreSQL :
```bash
createdb sntp_capitalisation
psql sntp_capitalisation < schema.sql
```

3. Configurer les variables d'environnement :
```bash
cp .env.local.example .env.local
# Éditer .env.local avec vos credentials
```

Exemple de fichier `.env.local` :
```
DATABASE_URL=postgres://postgres:postgres@localhost:5432/sntp_capitalisation
```

4. Compiler et lancer le serveur :
```bash
cargo run
```

Le site sera accessible sur `http://localhost:3000`

## 🏗️ Structure du projet

```
sntp_capitalisation/
├── src/
│   ├── main.rs          # Point d'entrée
│   ├── routes.rs        # Gestionnaires de routes
│   └── templates.rs     # Définitions de templates
├── templates/
│   ├── base.html        # Template de base
│   └── index.html       # Page d'accueil
├── assets/
│   ├── logo.png         # Logo de l'entreprise
│   └── style.css        # Styles CSS
├── schema.sql           # Schéma de base de données
└── Cargo.toml           # Dépendances Rust
```

## 🛠️ Développement

### Lancer en mode développement
```bash
cargo run
```

### Vérifier le code
```bash
cargo check
```

### Compiler en mode release
```bash
cargo build --release
```

## 📝 License

Propriétaire - SNTP Capitalisation © 2023

## 📧 Contact

Pour toute question ou demande de services, contactez-nous via le formulaire sur le site web.
