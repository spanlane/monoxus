use iconoxus::lucide::Star;
use monoxus::RatingGroup;

rsx! {
    RatingGroup {
        default_value: 3.0,
        render_items: move |items: Vec<RatingGroup::ItemData>| rsx! {
            for item in items {
                RatingGroup::Item {
                    index: item.index,
                    match item.state {
                        RatingGroup::ItemState::Active => rsx! { Star { fill: "currentColor", "aria-hidden": "true" } },
                        RatingGroup::ItemState::Partial => rsx! { Star { fill: "currentColor", "aria-hidden": "true" } },
                        RatingGroup::ItemState::Inactive => rsx! { Star { "aria-hidden": "true" } },
                    }
                }
            }
        },
    }
}