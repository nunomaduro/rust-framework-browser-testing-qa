pub use app::models::{Doc, Team, User};
pub use laravel::model::{create, update};
pub use laravel::testing::Page;
pub use laravel::testing::prelude::*;

/// Two teams, their members, and their documents. Every password is `password`.
///
/// | Doc | Title | Author | Team | State |
/// | --- | --- | --- | --- | --- |
/// | 1 | Handbook | Eddie | Acme | published, public |
/// | 2 | Roadmap | Eddie | Acme | published, team |
/// | 3 | Draft plan | Eddie | Acme | draft, team |
/// | 4 | Erin's notes | Erin | Acme | draft, team |
/// | 5 | Pricing | Erin | Acme | published, team, locked |
/// | 6 | Globex secrets | Gus | Globex | published, team |
/// | 7 | Globex launch | Gus | Globex | published, public |
pub struct World {
    pub acme: Team,
    pub ada: User,
    pub eddie: User,
    pub erin: User,
    pub vic: User,
    pub sam: User,
    pub gus: User,
    pub docs: Vec<Doc>,
}

impl World {
    /// The user named `who`, or `None` for `"guest"`.
    pub fn user(&self, who: &str) -> Option<&User> {
        match who {
            "guest" => None,
            "ada" => Some(&self.ada),
            "eddie" => Some(&self.eddie),
            "erin" => Some(&self.erin),
            "vic" => Some(&self.vic),
            "sam" => Some(&self.sam),
            "gus" => Some(&self.gus),
            other => panic!("no user is called {other}"),
        }
    }

    /// Document `number`, counting from 1.
    pub fn doc(&self, number: usize) -> Doc {
        self.docs[number - 1].clone()
    }
}

async fn member(team: &Team, name: &str, role: &str, suspended: bool) -> User {
    let email = format!("{}@example.com", name.to_lowercase());
    create!(User {
        team_id: team.id,
        name,
        email: &email,
        password: "password",
        role,
        suspended,
    })
    .await
    .expect("the user should be created")
}

async fn doc(author: &User, title: &str, status: &str, visibility: &str, locked: bool) -> Doc {
    create!(Doc {
        team_id: author.team_id,
        user_id: author.id,
        title,
        body: &format!("The text of {title}."),
        status,
        visibility,
        locked,
    })
    .await
    .expect("the document should be created")
}

pub async fn world() -> World {
    let acme = create!(Team { name: "Acme" }).await.expect("the team should be created");
    let globex = create!(Team { name: "Globex" }).await.expect("the team should be created");

    let ada = member(&acme, "Ada", "admin", false).await;
    let eddie = member(&acme, "Eddie", "editor", false).await;
    let erin = member(&acme, "Erin", "editor", false).await;
    let vic = member(&acme, "Vic", "viewer", false).await;
    let sam = member(&acme, "Sam", "editor", true).await;
    let gus = member(&globex, "Gus", "editor", false).await;

    let docs = vec![
        doc(&eddie, "Handbook", "published", "public", false).await,
        doc(&eddie, "Roadmap", "published", "team", false).await,
        doc(&eddie, "Draft plan", "draft", "team", false).await,
        doc(&erin, "Erin's notes", "draft", "team", false).await,
        doc(&erin, "Pricing", "published", "team", true).await,
        doc(&gus, "Globex secrets", "published", "team", false).await,
        doc(&gus, "Globex launch", "published", "public", false).await,
    ];

    World { acme, ada, eddie, erin, vic, sam, gus, docs }
}

/// Visit `path` as `who`, or as a guest.
pub async fn visit_as(app: &Application, world: &World, who: &str, path: &str) -> Page {
    match world.user(who) {
        Some(user) => app.visit(path).acting_as(user).await,
        None => app.visit(path).await,
    }
}

/// Sign in through the login form.
pub async fn log_in(page: Page, email: &str) -> Page {
    page.navigate("/login")
        .fill("email", email)
        .fill("password", "password")
        .press("Sign in")
        .await
}

/// Send a form from the page that the page doesn't offer, as someone tampering with it would,
/// with the page's CSRF token.
pub async fn forge(page: Page, method: &str, action: &str) -> Page {
    page.script(&format!(
        "() => {{
            const form = document.createElement('form');
            form.method = 'post';
            form.action = {action:?};
            for (const [name, value] of [['_token', document.querySelector('meta[name=csrf-token]').content], ['_method', {method:?}]]) {{
                const input = document.createElement('input');
                input.type = 'hidden';
                input.name = name;
                input.value = value;
                form.append(input);
            }}
            document.body.append(form);
            form.submit();
        }}"
    ))
    .await;
    page
}

/// Generate one test per row, each calling `$check` with the row's arguments.
macro_rules! cases {
    ($check:path { $($name:ident: ($($argument:expr),* $(,)?),)* }) => {
        $(
            #[laravel::test]
            async fn $name(app: Application) {
                $check(app, $($argument),*).await;
            }
        )*
    };
}
pub(crate) use cases;
