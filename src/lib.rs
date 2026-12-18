//! Starter hook for the Health Indicators Sunrise port.
//! The current scaffold only confirms that the pinned native SDK can be used.
//! Health rendering still needs implementation against the v0.9.3 client API.
use mod_api::{self, Hooks, PlayerLoggedInEvent, ServerHost, Text};

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            let _ = player.tell(host, Text::literal(greeting(event.name)));
        }
    }
}

fn greeting(player: &str) -> String {
    format!("health_indicators says hello, {player}!")
}

#[cfg(test)]
mod tests {
    #[test]
    fn greets_the_player_by_name() {
        assert_eq!(super::greeting("Alex"), "health_indicators says hello, Alex!");
    }
}
