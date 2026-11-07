use super::*;
use crate::{calendar::CalendarDate, circle::CircleRequest, enrollment::JoinRequest};
use soroban_sdk::{contract, contractimpl, testutils::Address as _, Address, Map};

const USDC: i128 = 10_000_000;

#[contract]
struct ArrearsHarness;

#[contractimpl]
impl ArrearsHarness {
    pub fn __constructor(env: Env, operator: Address, assessor: Address, guardian: Address) {
        circle::initialize(&env, operator).unwrap();
        access::initialize(&env, assessor, guardian).unwrap();
    }
}

fn fixture() -> (Env, Address, Circle, Enrollment) {
    let env = Env::default();
    env.mock_all_auths();
    let operator = Address::generate(&env);
    let assessor = Address::generate(&env);
    let guardian = Address::generate(&env);
    let contract = env.register(ArrearsHarness, (operator, assessor.clone(), guardian));
    let (circle, record) = env.as_contract(&contract, || {
        let circle = circle::create(
            &env,
            BytesN::from_array(&env, &[1; 32]),
            CircleRequest {
                duration_months: 6,
                payout_amount: 180 * USDC,
                cohort: CalendarDate {
                    year: 2026,
                    month: 11,
                    day: 1,
                },
            },
        )
        .unwrap();
        let record = Enrollment {
            id: BytesN::from_array(&env, &[2; 32]),
            request: JoinRequest {
                circle_id: circle.id.clone(),
                member: Address::generate(&env),
                slot: 1,
                accept_binding: false,
            },
            joined_at: circle.calendar.opens_at,
            exit_deadline: circle.calendar.join_cutoff - 172_800,
            binding_at_join: false,
            assessment_version: 1,
            assessment_hash: BytesN::from_array(&env, &[3; 32]),
            assessment_issuer: assessor,
            monthly_capacity_at_join: 100 * USDC,
            status: EnrollmentStatus::Enrolled,
            ended_at: 0,
            payments: Map::new(&env),
            actual_member_paid: 0,
            refundable_paid: 0,
            refund_due: 0,
            refund_paid: 0,
            completed: false,
        };
        enrollment::save_record(&env, &record).unwrap();
        (circle, record)
    });
    (env, contract, circle, record)
}

#[test]
fn inclusive_deadline_two_penalties_and_capped_daily_fee() {
    let (env, contract, circle, record) = fixture();
    env.as_contract(&contract, || {
        let first = circle.calendar.rounds.get(0).unwrap();
        let second = circle.calendar.rounds.get(1).unwrap();
        let at_deadline = catch_up(&env, &record, &circle, first.contribution_deadline).unwrap();
        assert!(at_deadline.episodes.is_empty());
        let first_miss = catch_up(&env, &record, &circle, first.contribution_deadline + 1).unwrap();
        assert_eq!(outstanding(&first_miss), Ok(10_260_000));
        let second_miss =
            catch_up(&env, &record, &circle, second.contribution_deadline + 1).unwrap();
        let episode = active_episode(&second_miss).unwrap();
        assert!(episode.suspended);
        assert_eq!(episode.penalty_assessments, 2);
        assert_eq!(episode.daily_base, 684_000_000);
        let before_daily =
            catch_up(&env, &record, &circle, second.payout_at + DAY_SECONDS - 1).unwrap();
        assert_eq!(active_episode(&before_daily).unwrap().daily_days, 0);
        let first_day = catch_up(&env, &record, &circle, second.payout_at + DAY_SECONDS).unwrap();
        assert_eq!(active_episode(&first_day).unwrap().daily_days, 1);
        assert_eq!(outstanding(&first_day), Ok(30_780_000 + 6_840_000));
        let delayed = catch_up(
            &env,
            &record,
            &circle,
            episode.default_at + DAY_SECONDS * 40,
        )
        .unwrap();
        assert_eq!(active_episode(&delayed).unwrap().daily_days, 30);
        assert_eq!(active_episode(&delayed).unwrap().penalty_assessments, 2);
        assert_eq!(outstanding(&delayed), Ok(30_780_000 + 205_200_000));
        let retry = catch_up(
            &env,
            &record,
            &circle,
            episode.default_at + DAY_SECONDS * 40,
        )
        .unwrap();
        assert_eq!(retry, delayed);
    });
}

#[test]
fn delayed_processing_matches_incremental_processing() {
    let (env, contract, circle, record) = fixture();
    env.as_contract(&contract, || {
        let first = circle.calendar.rounds.get(0).unwrap().contribution_deadline;
        let final_time = first + DEFAULT_SECONDS;
        let delayed = catch_up(&env, &record, &circle, final_time).unwrap();
        env.storage()
            .persistent()
            .remove(&StorageKey::Arrears(record.id.clone()));
        for day in 1..=90 {
            catch_up(&env, &record, &circle, first + day * DAY_SECONDS).unwrap();
        }
        let incremental = load(&env, record.id.clone());
        assert_eq!(delayed, incremental);
    });
}

#[test]
fn partial_payment_reduces_next_penalty_base_without_resetting_clock() {
    let (env, contract, circle, record) = fixture();
    env.as_contract(&contract, || {
        let first = circle.calendar.rounds.get(0).unwrap().contribution_deadline;
        let second = circle.calendar.rounds.get(1).unwrap().contribution_deadline;
        catch_up(&env, &record, &circle, first + 1).unwrap();
        let mut obligation = obligation::get(&env, record.id.clone(), 1).unwrap();
        obligation.allocate(171_000_000).unwrap();
        obligation::save(&env, &obligation).unwrap();
        let state = catch_up(&env, &record, &circle, second + 1).unwrap();
        assert_eq!(active_episode(&state).unwrap().first_missed_at, first);
        assert_eq!(active_episode(&state).unwrap().daily_base, 513_000_000);
        assert_eq!(outstanding(&state), Ok(10_260_000 + 15_390_000));
    });
}

#[test]
fn exact_day_ninety_cure_wins_and_new_episode_is_independent() {
    let (env, contract, circle, record) = fixture();
    env.as_contract(&contract, || {
        let first = circle.calendar.rounds.get(0).unwrap().contribution_deadline;
        let cutoff = first + DEFAULT_SECONDS;
        let mut state = catch_up(&env, &record, &circle, cutoff).unwrap();
        assert!(!conversion_due(&state, cutoff));
        for round in circle.calendar.rounds.iter() {
            if round.contribution_deadline >= cutoff {
                break;
            }
            let mut obligation = obligation::get(&env, record.id.clone(), round.period).unwrap();
            obligation
                .allocate(obligation.remaining().unwrap())
                .unwrap();
            obligation::save(&env, &obligation).unwrap();
        }
        let charges = outstanding(&state).unwrap();
        allocate_charges(&mut state, charges).unwrap();
        assert!(maybe_cure(&env, &record, &circle, &mut state, cutoff).unwrap());
        assert!(active_episode(&state).is_none());
        let later = circle.calendar.rounds.get(3).unwrap().contribution_deadline + 1;
        let next = catch_up(&env, &record, &circle, later).unwrap();
        assert_eq!(active_episode(&next).unwrap().number, 2);
        assert_eq!(active_episode(&next).unwrap().penalty_assessments, 1);
        assert!(!active_episode(&next).unwrap().suspended);
    });
}

#[test]
fn charges_allocate_by_economic_due_time_and_stable_ties() {
    let env = Env::default();
    let mut state = ArrearsState {
        enrollment_id: BytesN::from_array(&env, &[9; 32]),
        processed_periods: 0,
        episodes: Vec::new(&env),
        charges: Vec::new(&env),
        default_finalized: false,
        processed_at: 0,
    };
    for (kind, due_at, amount) in [
        (ChargeKind::Penalty, 10, 10),
        (ChargeKind::DailyFee, 9, 3),
        (ChargeKind::Penalty, 9, 4),
    ] {
        state.charges.push_back(ArrearsCharge {
            episode: 1,
            kind,
            ordinal: 1,
            due_at,
            amount,
            paid: 0,
            offset: 0,
        });
    }
    allocate_charges(&mut state, 5).unwrap();
    assert_eq!(state.charges.get(2).unwrap().paid, 4);
    assert_eq!(state.charges.get(1).unwrap().paid, 1);
    assert_eq!(state.charges.get(0).unwrap().paid, 0);
    offset_charges(&mut state, 2).unwrap();
    assert_eq!(state.charges.get(1).unwrap().offset, 2);
    assert_eq!(outstanding(&state), Ok(10));
}

#[test]
fn category_fractional_carry_survives_repeated_small_assessments() {
    assert_eq!(percentage(33, 3, 0), Ok((0, 99)));
    assert_eq!(percentage(33, 3, 99), Ok((1, 98)));
    let mut carry = 0;
    let mut total = 0;
    for _ in 0..30 {
        let (charge, next) = percentage(7, 1, carry).unwrap();
        carry = next;
        total += charge;
    }
    assert_eq!(total, 2);
    assert_eq!(carry, 10);
}
