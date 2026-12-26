use monoxus::Separator;

const PRIMARY_LINKS: [(&str, &str); 4] = [
    ("#home", "Home"),
    ("#pricing", "Pricing"),
    ("#blog", "Blog"),
    ("#support", "Support"),
];
const ACCOUNT_LINKS: [(&str, &str); 2] = [
    ("#login", "Log in"),
    ("#signup", "Sign up"),
];

rsx! {
    nav {
        "aria-label": "Primary navigation",
        for (href, label) in PRIMARY_LINKS {
            a {
                href: href,
                "{label}"
            }
        }
        Separator {
            orientation: Separator::Orientation::Vertical,
        }
        for (href, label) in ACCOUNT_LINKS {
            a {
                href: href,
                "{label}"
            }
        }
    }
}