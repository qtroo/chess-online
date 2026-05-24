mod state_compute {
    use super::super::{Cache, Game, State};
    use crate::man::{Body, Loc, Man, Tribe};
    #[test]
    fn check_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('e', 3).unwrap(),
                tribe: Tribe::Chaos,
            },
        ];
        assert_eq![
            Game {
                cache: Cache {
                    bak: (men.clone(), 0),
                    men: men.clone(),
                    state: State::Neutral,
                    turn: Tribe::Order,
                },
                deltas: Vec::new(),
                men0: men,
            }
            .state_compute(),
            Ok(State::Check),
        ];
    }
    #[test]
    fn checkmate_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('c', 1).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('c', 2).unwrap(),
                tribe: Tribe::Chaos,
            },
        ];
        assert_eq![
            Game {
                cache: Cache {
                    bak: (men.clone(), 0),
                    men: men.clone(),
                    state: State::Neutral,
                    turn: Tribe::Order,
                },
                deltas: Vec::new(),
                men0: men,
            }
            .state_compute(),
            Ok(State::Checkmate),
        ];
    }
    #[test]
    fn king_sacrifice_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('e', 6).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        assert![
            Game {
                cache: Cache {
                    bak: (men.clone(), 0),
                    men: men.clone(),
                    state: State::Neutral,
                    turn: Tribe::Order,
                },
                deltas: Vec::new(),
                men0: men,
            }
            .state_compute()
            .is_err(),
        ];
    }
    #[test]
    fn stalemate_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('d', 2).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('f', 2).unwrap(),
                tribe: Tribe::Chaos,
            },
        ];
        assert_eq![
            Game {
                cache: Cache {
                    bak: (men.clone(), 0),
                    men: men.clone(),
                    state: State::Neutral,
                    turn: Tribe::Order,
                },
                deltas: Vec::new(),
                men0: men,
            }
            .state_compute(),
            Ok(State::Stalemate),
        ];
    }
}
mod step_validate {
    use super::super::{Cache, Game, State, Step};
    use crate::man::{Body, Loc, Man, Tribe};
    #[test]
    fn after_partner_step_castling_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('h', 2).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        let mut game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        game.evolve(&Step {
            dst: Loc::new('h', 1).unwrap(),
            promo: None,
            src: Loc::new('h', 2).unwrap(),
        })
        .unwrap();
        game.evolve(&Step {
            dst: Loc::new('d', 8).unwrap(),
            promo: None,
            src: Loc::new('e', 8).unwrap(),
        })
        .unwrap();
        assert![
            game.step_validate(&Step {
                dst: Loc::new('g', 1).unwrap(),
                promo: None,
                src: Loc::new('e', 1).unwrap(),
            })
            .is_err(),
        ];
    }
    #[test]
    fn after_step_advance_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('e', 2).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        let mut game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        game.evolve(&Step {
            dst: Loc::new('e', 4).unwrap(),
            promo: None,
            src: Loc::new('e', 2).unwrap(),
        })
        .unwrap();
        game.evolve(&Step {
            dst: Loc::new('d', 8).unwrap(),
            promo: None,
            src: Loc::new('e', 8).unwrap(),
        })
        .unwrap();
        assert![
            game.step_validate(&Step {
                dst: Loc::new('e', 6).unwrap(),
                promo: None,
                src: Loc::new('e', 4).unwrap(),
            })
            .is_err(),
        ];
    }
    #[test]
    fn after_step_castling_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 2).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('h', 1).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        let mut game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        game.evolve(&Step {
            dst: Loc::new('e', 1).unwrap(),
            promo: None,
            src: Loc::new('e', 2).unwrap(),
        })
        .unwrap();
        game.evolve(&Step {
            dst: Loc::new('d', 8).unwrap(),
            promo: None,
            src: Loc::new('e', 8).unwrap(),
        })
        .unwrap();
        assert![
            game.step_validate(&Step {
                dst: Loc::new('g', 1).unwrap(),
                promo: None,
                src: Loc::new('e', 1).unwrap(),
            })
            .is_err(),
        ];
    }
    #[test]
    fn bishop_valid_steps_test() {
        let men = vec![
            Man {
                body: Body::Bishop,
                loc: Loc::new('c', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
        ];
        let game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        assert_eq![
            ('a'..='h')
                .flat_map(|file| (1..=8).map(move |rank| Loc::new(file, rank).unwrap()))
                .filter(|&dst| game
                    .step_validate(&Step {
                        dst,
                        promo: None,
                        src: Loc::new('c', 1).unwrap(),
                    })
                    .is_ok())
                .collect::<Vec<_>>(),
            [
                Loc::new('a', 3).unwrap(),
                Loc::new('b', 2).unwrap(),
                Loc::new('d', 2).unwrap(),
                Loc::new('e', 3).unwrap(),
                Loc::new('f', 4).unwrap(),
                Loc::new('g', 5).unwrap(),
                Loc::new('h', 6).unwrap(),
            ],
        ];
    }
    #[test]
    fn castling_in_check_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('e', 3).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('h', 1).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        assert![
            Game {
                cache: Cache {
                    bak: (men.clone(), 0),
                    men: men.clone(),
                    state: State::Neutral,
                    turn: Tribe::Order,
                },
                deltas: Vec::new(),
                men0: men,
            }
            .step_validate(&Step {
                dst: Loc::new('g', 1).unwrap(),
                promo: None,
                src: Loc::new('e', 1).unwrap(),
            })
            .is_err(),
        ];
    }
    #[test]
    fn castling_into_check_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('g', 3).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('h', 1).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        assert![
            Game {
                cache: Cache {
                    bak: (men.clone(), 0),
                    men: men.clone(),
                    state: State::Neutral,
                    turn: Tribe::Order,
                },
                deltas: Vec::new(),
                men0: men,
            }
            .step_validate(&Step {
                dst: Loc::new('g', 1).unwrap(),
                promo: None,
                src: Loc::new('e', 1).unwrap(),
            })
            .is_err(),
        ];
    }
    #[test]
    fn castling_through_check_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('f', 3).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('h', 1).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        assert![
            Game {
                cache: Cache {
                    bak: (men.clone(), 0),
                    men: men.clone(),
                    state: State::Neutral,
                    turn: Tribe::Order,
                },
                deltas: Vec::new(),
                men0: men,
            }
            .step_validate(&Step {
                dst: Loc::new('g', 1).unwrap(),
                promo: None,
                src: Loc::new('e', 1).unwrap(),
            })
            .is_err(),
        ];
    }
    #[test]
    fn king_valid_steps_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('a', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('h', 1).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        let game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        assert_eq![
            ('a'..='h')
                .flat_map(|file| (1..=8).map(move |rank| Loc::new(file, rank).unwrap()))
                .filter(|&dst| game
                    .step_validate(&Step {
                        dst,
                        promo: None,
                        src: Loc::new('e', 1).unwrap(),
                    })
                    .is_ok())
                .collect::<Vec<_>>(),
            [
                Loc::new('c', 1).unwrap(),
                Loc::new('d', 1).unwrap(),
                Loc::new('d', 2).unwrap(),
                Loc::new('e', 2).unwrap(),
                Loc::new('f', 1).unwrap(),
                Loc::new('f', 2).unwrap(),
                Loc::new('g', 1).unwrap(),
            ],
        ];
    }
    #[test]
    fn knight_valid_steps_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Knight,
                loc: Loc::new('b', 1).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        let game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        assert_eq![
            ('a'..='h')
                .flat_map(|file| (1..=8).map(move |rank| Loc::new(file, rank).unwrap()))
                .filter(|&dst| game
                    .step_validate(&Step {
                        dst,
                        promo: None,
                        src: Loc::new('b', 1).unwrap(),
                    })
                    .is_ok())
                .collect::<Vec<_>>(),
            [
                Loc::new('a', 3).unwrap(),
                Loc::new('c', 3).unwrap(),
                Loc::new('d', 2).unwrap(),
            ],
        ];
    }
    #[test]
    fn not_right_after_victim_step_ep_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('d', 7).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('e', 2).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        let mut game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        game.evolve(&Step {
            dst: Loc::new('e', 4).unwrap(),
            promo: None,
            src: Loc::new('e', 2).unwrap(),
        })
        .unwrap();
        game.evolve(&Step {
            dst: Loc::new('d', 5).unwrap(),
            promo: None,
            src: Loc::new('d', 7).unwrap(),
        })
        .unwrap();
        game.evolve(&Step {
            dst: Loc::new('e', 5).unwrap(),
            promo: None,
            src: Loc::new('e', 4).unwrap(),
        })
        .unwrap();
        game.evolve(&Step {
            dst: Loc::new('d', 8).unwrap(),
            promo: None,
            src: Loc::new('e', 8).unwrap(),
        })
        .unwrap();
        assert![
            game.evolve(&Step {
                dst: Loc::new('d', 6).unwrap(),
                promo: None,
                src: Loc::new('e', 5).unwrap(),
            })
            .is_err(),
        ];
    }
    #[test]
    fn pawn_valid_steps_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('e', 2).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        let game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        assert_eq![
            ('a'..='h')
                .flat_map(|file| (1..=8).map(move |rank| Loc::new(file, rank).unwrap()))
                .filter(|&dst| game
                    .step_validate(&Step {
                        dst,
                        promo: None,
                        src: Loc::new('e', 2).unwrap(),
                    })
                    .is_ok())
                .collect::<Vec<_>>(),
            [Loc::new('e', 3).unwrap(), Loc::new('e', 4).unwrap()],
        ];
    }
    #[test]
    fn pin_test() {
        let men = vec![
            Man {
                body: Body::Bishop,
                loc: Loc::new('b', 4).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('d', 2).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        assert![
            Game {
                cache: Cache {
                    bak: (men.clone(), 0),
                    men: men.clone(),
                    state: State::Neutral,
                    turn: Tribe::Order,
                },
                deltas: Vec::new(),
                men0: men,
            }
            .step_validate(&Step {
                dst: Loc::new('d', 4).unwrap(),
                promo: None,
                src: Loc::new('d', 2).unwrap(),
            })
            .is_err(),
        ];
    }
    #[test]
    fn queen_valid_steps_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Queen,
                loc: Loc::new('d', 1).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        let game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        assert_eq![
            ('a'..='h')
                .flat_map(|file| (1..=8).map(move |rank| Loc::new(file, rank).unwrap()))
                .filter(|&dst| game
                    .step_validate(&Step {
                        dst,
                        promo: None,
                        src: Loc::new('d', 1).unwrap(),
                    })
                    .is_ok())
                .collect::<Vec<_>>(),
            [
                Loc::new('a', 1).unwrap(),
                Loc::new('a', 4).unwrap(),
                Loc::new('b', 1).unwrap(),
                Loc::new('b', 3).unwrap(),
                Loc::new('c', 1).unwrap(),
                Loc::new('c', 2).unwrap(),
                Loc::new('d', 2).unwrap(),
                Loc::new('d', 3).unwrap(),
                Loc::new('d', 4).unwrap(),
                Loc::new('d', 5).unwrap(),
                Loc::new('d', 6).unwrap(),
                Loc::new('d', 7).unwrap(),
                Loc::new('d', 8).unwrap(),
                Loc::new('e', 2).unwrap(),
                Loc::new('f', 3).unwrap(),
                Loc::new('g', 4).unwrap(),
                Loc::new('h', 5).unwrap(),
            ],
        ];
    }
    #[test]
    fn rook_valid_steps_test() {
        let men = vec![
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('a', 1).unwrap(),
                tribe: Tribe::Order,
            },
        ];
        let game = Game {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        };
        assert_eq![
            ('a'..='h')
                .flat_map(|file| (1..=8).map(move |rank| Loc::new(file, rank).unwrap()))
                .filter(|&dst| game
                    .step_validate(&Step {
                        dst,
                        promo: None,
                        src: Loc::new('a', 1).unwrap(),
                    })
                    .is_ok())
                .collect::<Vec<_>>(),
            [
                Loc::new('a', 2).unwrap(),
                Loc::new('a', 3).unwrap(),
                Loc::new('a', 4).unwrap(),
                Loc::new('a', 5).unwrap(),
                Loc::new('a', 6).unwrap(),
                Loc::new('a', 7).unwrap(),
                Loc::new('a', 8).unwrap(),
                Loc::new('b', 1).unwrap(),
                Loc::new('c', 1).unwrap(),
                Loc::new('d', 1).unwrap(),
            ],
        ];
    }
}
use super::{Game, State, Step};
use crate::man::{Body, Loc};
fn perft(game: &Game, depth: u8) -> u64 {
    if depth == 0 || matches![game.state(), State::Checkmate | State::Stalemate] {
        return 0;
    }
    let mut total = 0;
    for delta in game
        .cache
        .men
        .iter()
        .filter(|man| man.tribe == game.cache.turn)
        .flat_map(|man| {
            ('a'..='h')
                .flat_map(|file| (1..=8).map(move |rank| Loc::new(file, rank).unwrap()))
                .flat_map(move |dst| {
                    let promos: &[_] = if man.body == Body::Pawn && matches![dst.rank(), 1 | 8] {
                        &[
                            Some(Body::Bishop),
                            Some(Body::Knight),
                            Some(Body::Queen),
                            Some(Body::Rook),
                        ]
                    } else {
                        &[None]
                    };
                    promos.iter().map(move |&promo| Step {
                        dst,
                        promo,
                        src: man.loc,
                    })
                })
        })
        .filter_map(|step| game.step_validate(&step).ok())
    {
        if depth == 1 {
            total += 1;
        } else {
            let mut clone = game.clone();
            clone.via_delta_evolve(&delta);
            if !matches![clone.state(), State::Checkmate | State::Stalemate] {
                total += perft(&clone, depth - 1);
            }
        }
    }
    total
}
#[test]
fn perft_run() {
    assert_eq![perft(&Default::default(), 1), 20];
    assert_eq![perft(&Default::default(), 2), 400];
    assert_eq![perft(&Default::default(), 3), 8902];
    assert_eq![perft(&Default::default(), 4), 197281];
    assert_eq![perft(&Default::default(), 5), 4865609];
    assert_eq![perft(&Default::default(), 6), 119060324];
    assert_eq![perft(&Default::default(), 7), 3195901860];
}
