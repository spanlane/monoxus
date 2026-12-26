use monoxus::Toast;
use monoxus_site::stories::toast_story::{ToastHeroList, ToastHeroTrigger};

rsx! {
    Toast::Provider {
        ToastHeroTrigger {}
        Toast::Portal {
            Toast::Viewport {
                ToastHeroList {}
            }
        }
    }
}