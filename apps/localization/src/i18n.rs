//! The app's own translations: strings with an English fallback, CLDR plural categories, and
//! numbers, prices, and dates written as each locale writes them.

use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    En,
    Fr,
    De,
    Pl,
    Ar,
}

pub const LOCALES: [Locale; 5] = [Locale::En, Locale::Fr, Locale::De, Locale::Pl, Locale::Ar];

impl Locale {
    pub fn parse(code: &str) -> Option<Self> {
        LOCALES.into_iter().find(|locale| locale.code() == code)
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Pl => "pl",
            Self::Ar => "ar",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fr => "Français",
            Self::De => "Deutsch",
            Self::Pl => "Polski",
            Self::Ar => "العربية",
        }
    }

    pub const fn dir(self) -> &'static str {
        if matches!(self, Self::Ar) { "rtl" } else { "ltr" }
    }

    /// Every string of the locale, with English for any it lacks.
    pub fn strings(self) -> BTreeMap<&'static str, &'static str> {
        let mut strings: BTreeMap<_, _> = table(Self::En).iter().copied().collect();
        strings.extend(table(self).iter().copied());
        strings
    }

    /// One string, with `:name` placeholders replaced.
    pub fn text(self, key: &str, replacements: &[(&str, String)]) -> String {
        let strings = self.strings();
        let mut text = strings.get(key).copied().unwrap_or(key).to_owned();
        for (name, value) in replacements {
            text = text.replace(&format!(":{name}"), value);
        }
        text
    }

    /// The CLDR plural category of a whole number.
    pub const fn plural(self, n: u64) -> &'static str {
        match self {
            Self::En | Self::De => {
                if n == 1 { "one" } else { "other" }
            }
            Self::Fr => {
                if n <= 1 {
                    "one"
                } else if n % 1_000_000 == 0 {
                    "many"
                } else {
                    "other"
                }
            }
            Self::Pl => {
                if n == 1 {
                    "one"
                } else if matches!(n % 10, 2..=4) && !matches!(n % 100, 12..=14) {
                    "few"
                } else {
                    "many"
                }
            }
            Self::Ar => match (n, n % 100) {
                (0, _) => "zero",
                (1, _) => "one",
                (2, _) => "two",
                (_, 3..=10) => "few",
                (_, 11..=99) => "many",
                _ => "other",
            },
        }
    }

    /// The plural string for `count` under `key`, such as `seats_left.few`.
    pub fn choice(self, key: &str, count: u64, replacements: &[(&str, String)]) -> String {
        let mut replacements = replacements.to_vec();
        replacements.push(("count", self.number(count)));
        self.text(&format!("{key}.{}", self.plural(count)), &replacements)
    }

    /// A whole number with the locale's grouping.
    pub fn number(self, n: u64) -> String {
        let digits = n.to_string();
        let (separator, least) = match self {
            Self::En | Self::Ar => (",", 4),
            Self::Fr => ("\u{202f}", 4),
            Self::De => (".", 4),
            // Polish groups only numbers of five digits or more...
            Self::Pl => ("\u{a0}", 5),
        };
        if digits.len() < least {
            return digits;
        }
        let mut grouped = String::new();
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index) % 3 == 0 {
                grouped.push_str(separator);
            }
            grouped.push(digit);
        }
        grouped
    }

    /// A price in euros, from cents.
    pub fn price(self, cents: u64) -> String {
        let decimal = if matches!(self, Self::En | Self::Ar) { "." } else { "," };
        let amount = format!("{}{decimal}{:02}", self.number(cents / 100), cents % 100);
        match self {
            Self::En => format!("€{amount}"),
            Self::Ar => format!("\u{200f}{amount}\u{a0}€"),
            _ => format!("{amount}\u{a0}€"),
        }
    }

    /// A date in the locale's long style.
    pub fn date(self, year: u32, month: usize, day: u32) -> String {
        let month = self.months()[month - 1];
        match self {
            Self::En => format!("{month} {day}, {year}"),
            Self::De => format!("{day}. {month} {year}"),
            _ => format!("{day} {month} {year}"),
        }
    }

    const fn months(self) -> [&'static str; 12] {
        match self {
            Self::En => ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
            Self::Fr => ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"],
            Self::De => ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"],
            Self::Pl => ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"],
            Self::Ar => ["يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر", "أكتوبر", "نوفمبر", "ديسمبر"],
        }
    }
}

fn table(locale: Locale) -> &'static [(&'static str, &'static str)] {
    match locale {
        Locale::En => &[
            ("title", "Concerts"),
            ("nav.home", "Concerts"),
            ("nav.book", "Book a seat"),
            ("language", "Language"),
            ("switch", "Switch"),
            ("next", "Next concert"),
            ("greeting", "Welcome back, :name!"),
            ("footer", "Prices include tax."),
            ("price", "Price"),
            ("capacity", "Hall capacity"),
            ("book.title", "Book a seat"),
            ("book.submit", "Book"),
            ("field.name", "name"),
            ("field.seats", "seats"),
            ("field.email", "email"),
            ("label.name", "Your name"),
            ("label.seats", "Seats"),
            ("label.email", "Email"),
            ("rule.required", "The :attribute field is required."),
            ("rule.between", "The :attribute field must be between :min and :max."),
            ("rule.email", "The :attribute field must be a valid email address."),
            ("rule.locale", "The selected language isn't available."),
            ("seats_left.one", ":count seat left"),
            ("seats_left.other", ":count seats left"),
            ("booked.one", "Booked :count seat for :name."),
            ("booked.other", "Booked :count seats for :name."),
        ],
        Locale::Fr => &[
            ("title", "Concerts"),
            ("nav.home", "Concerts"),
            ("nav.book", "Réserver une place"),
            ("language", "Langue"),
            ("switch", "Changer"),
            ("next", "Concert suivant"),
            ("greeting", "Bon retour, :name !"),
            ("footer", "Les prix incluent la TVA."),
            ("price", "Prix"),
            ("capacity", "Capacité de la salle"),
            ("book.title", "Réserver une place"),
            ("book.submit", "Réserver"),
            ("field.name", "nom"),
            ("field.seats", "places"),
            ("field.email", "e-mail"),
            ("label.name", "Votre nom"),
            ("label.seats", "Places"),
            ("label.email", "E-mail"),
            ("rule.required", "Le champ :attribute est obligatoire."),
            ("rule.between", "Le champ :attribute doit être compris entre :min et :max."),
            ("rule.email", "Le champ :attribute doit être une adresse e-mail valide."),
            ("rule.locale", "La langue choisie n'est pas disponible."),
            ("seats_left.one", ":count place restante"),
            ("seats_left.many", ":count de places restantes"),
            ("seats_left.other", ":count places restantes"),
            ("booked.one", ":count place réservée pour :name."),
            ("booked.other", ":count places réservées pour :name."),
        ],
        Locale::De => &[
            ("title", "Konzerte"),
            ("nav.home", "Konzerte"),
            ("nav.book", "Platz buchen"),
            ("language", "Sprache"),
            ("switch", "Wechseln"),
            ("next", "Nächstes Konzert"),
            ("greeting", "Willkommen zurück, :name!"),
            ("footer", "Preise inkl. MwSt."),
            ("price", "Preis"),
            ("capacity", "Saalkapazität"),
            ("book.title", "Platz buchen"),
            ("book.submit", "Buchen"),
            ("field.name", "Name"),
            ("field.seats", "Plätze"),
            ("field.email", "E-Mail"),
            ("label.name", "Ihr Name"),
            ("label.seats", "Plätze"),
            ("label.email", "E-Mail"),
            ("rule.required", "Das Feld :attribute ist erforderlich."),
            ("rule.between", "Das Feld :attribute muss zwischen :min und :max liegen."),
            ("rule.email", "Das Feld :attribute muss eine gültige E-Mail-Adresse sein."),
            ("rule.locale", "Die gewählte Sprache ist nicht verfügbar."),
            ("seats_left.one", ":count Platz frei"),
            ("seats_left.other", ":count Plätze frei"),
            ("booked.one", ":count Platz für :name gebucht."),
            ("booked.other", ":count Plätze für :name gebucht."),
        ],
        // Polish has no footer yet, so it falls back to English...
        Locale::Pl => &[
            ("title", "Koncerty"),
            ("nav.home", "Koncerty"),
            ("nav.book", "Zarezerwuj miejsce"),
            ("language", "Język"),
            ("switch", "Zmień"),
            ("next", "Następny koncert"),
            ("greeting", "Witaj ponownie, :name!"),
            ("price", "Cena"),
            ("capacity", "Pojemność sali"),
            ("book.title", "Zarezerwuj miejsce"),
            ("book.submit", "Zarezerwuj"),
            ("field.name", "imię"),
            ("field.seats", "miejsca"),
            ("field.email", "e-mail"),
            ("label.name", "Twoje imię"),
            ("label.seats", "Miejsca"),
            ("label.email", "E-mail"),
            ("rule.required", "Pole :attribute jest wymagane."),
            ("rule.between", "Pole :attribute musi mieścić się między :min a :max."),
            ("rule.email", "Pole :attribute musi być prawidłowym adresem e-mail."),
            ("rule.locale", "Wybrany język jest niedostępny."),
            ("seats_left.one", ":count miejsce wolne"),
            ("seats_left.few", ":count miejsca wolne"),
            ("seats_left.many", ":count miejsc wolnych"),
            ("booked.one", "Zarezerwowano :count miejsce dla :name."),
            ("booked.few", "Zarezerwowano :count miejsca dla :name."),
            ("booked.many", "Zarezerwowano :count miejsc dla :name."),
        ],
        Locale::Ar => &[
            ("title", "حفلات"),
            ("nav.home", "حفلات"),
            ("nav.book", "احجز مقعدًا"),
            ("language", "اللغة"),
            ("switch", "تغيير"),
            ("next", "الحفل التالي"),
            ("greeting", "مرحبًا بعودتك، :name!"),
            ("footer", "الأسعار شاملة الضريبة."),
            ("price", "السعر"),
            ("capacity", "سعة القاعة"),
            ("book.title", "احجز مقعدًا"),
            ("book.submit", "احجز"),
            ("field.name", "الاسم"),
            ("field.seats", "المقاعد"),
            ("field.email", "البريد الإلكتروني"),
            ("label.name", "اسمك"),
            ("label.seats", "المقاعد"),
            ("label.email", "البريد الإلكتروني"),
            ("rule.required", "حقل :attribute مطلوب."),
            ("rule.between", "يجب أن يكون حقل :attribute بين :min و :max."),
            ("rule.email", "يجب أن يكون حقل :attribute عنوان بريد إلكتروني صالحًا."),
            ("rule.locale", "اللغة المختارة غير متاحة."),
            ("seats_left.zero", "لا مقاعد متبقية"),
            ("seats_left.one", "مقعد واحد متبقٍ"),
            ("seats_left.two", "مقعدان متبقيان"),
            ("seats_left.few", ":count مقاعد متبقية"),
            ("seats_left.many", ":count مقعدًا متبقيًا"),
            ("seats_left.other", ":count مقعد متبقٍ"),
            ("booked.one", "تم حجز مقعد واحد لـ :name."),
            ("booked.two", "تم حجز مقعدين لـ :name."),
            ("booked.few", "تم حجز :count مقاعد لـ :name."),
            ("booked.many", "تم حجز :count مقعدًا لـ :name."),
            ("booked.other", "تم حجز :count مقعد لـ :name."),
        ],
    }
}
