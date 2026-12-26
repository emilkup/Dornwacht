//! Play fixed openings using only the player's budget and normal wave rewards.
use super::{Book, Game, Phase, tests::clear_wave};

#[test]
fn the_opening_is_forgiving_but_standing_still_loses() {
    let book = Book::load();
    let mut game = Game::new(&book, 0);
    for tile in [(2, 1), (3, 1), (3, 3)] {
        assert!(game.build(&book, tile, 0));
    }
    clear_wave(&mut game, &book);
    assert_eq!(game.lives, book.levels[0].lives);
    while game.phase == Phase::Ready {
        clear_wave(&mut game, &book);
    }
    assert_eq!(game.phase, Phase::Defeat);
}

#[test]
fn the_final_keep_rewards_mixing_even_with_upgrades() {
    let book = Book::load();
    // Build on either side of the final straight, where the towers also
    // cover the outer loop. Upgrade existing towers before adding more.
    let defend = |kinds: &[usize]| {
        let mut game = Game::new(&book, 5);
        while game.phase == Phase::Ready {
            for i in 0..game.towers.len() {
                game.upgrade(&book, i);
            }
            for x in 3..=7 {
                for y in [5, 3, 6, 2] {
                    let kind = kinds[game.towers.len() % kinds.len()];
                    game.build(&book, (x, y), kind);
                }
            }
            clear_wave(&mut game, &book);
        }
        game.stars(&book)
    };
    assert_eq!(defend(&[0, 2, 1]), 3, "arrows, frost and cannon");
    assert_eq!(defend(&[0]), 0, "arrows alone");
    assert_eq!(defend(&[1]), 0, "cannons alone");
}
