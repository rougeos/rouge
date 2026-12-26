//! How many questions to polkit may wait at once. A call that wants no reply
//! is not counted by the bus, and each one waiting takes memory.

use std::sync::{Mutex, MutexGuard};

use tokio::sync::Semaphore;

const AT_ONCE: usize = 8;
/// Of one account: nobody takes all the places from the person in front.
const PER_ACCOUNT: usize = 2;

pub struct Questions {
    all: Semaphore,
    /// The account of each question that waits.
    accounts: Mutex<Vec<u32>>,
}

/// A place among one account's questions, given back when dropped.
struct Place<'a>(&'a Questions, u32);

impl Drop for Place<'_> {
    fn drop(&mut self) {
        let mut accounts = self.0.accounts();
        if let Some(i) = accounts.iter().position(|&a| a == self.1) {
            accounts.swap_remove(i);
        }
    }
}

impl Questions {
    pub const fn new() -> Questions {
        Questions { all: Semaphore::const_new(AT_ONCE), accounts: Mutex::new(Vec::new()) }
    }

    fn accounts(&self) -> MutexGuard<'_, Vec<u32>> {
        // A panic ends the process (panic = "abort").
        self.accounts.lock().expect("the accounts")
    }

    fn place(&self, account: u32) -> Option<Place<'_>> {
        let mut accounts = self.accounts();
        if accounts.iter().filter(|&&a| a == account).count() >= PER_ACCOUNT {
            return None;
        }
        accounts.push(account);
        Some(Place(self, account))
    }

    /// The answer to `question`, or no, unasked, when there is no place for
    /// it: among all, or among those of the account that `account` finds.
    pub async fn ask(
        &self,
        account: impl Future<Output = Option<u32>>,
        question: impl Future<Output = bool>,
    ) -> bool {
        let Ok(_slot) = self.all.try_acquire() else {
            return false;
        };
        let Some(_place) = account.await.and_then(|a| self.place(a)) else {
            return false;
        };
        question.await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `account`'s question is asked while those of `waiting` wait.
    async fn asked(questions: &Questions, waiting: &[u32], account: u32) -> bool {
        match waiting.split_first() {
            None => questions.ask(async { Some(account) }, async { true }).await,
            Some((&first, rest)) => {
                questions
                    .ask(async { Some(first) }, Box::pin(asked(questions, rest, account)))
                    .await
            }
        }
    }

    #[tokio::test]
    async fn two_questions_of_one_account_wait_and_no_third() {
        let questions = Questions::new();
        assert!(asked(&questions, &[1000], 1000).await);
        assert!(!asked(&questions, &[1000, 1000], 1000).await);
        assert!(asked(&questions, &[1000, 1000], 1001).await);
        // The places are given back.
        assert!(asked(&questions, &[1000], 1000).await);
    }

    #[tokio::test]
    async fn eight_questions_wait_and_no_ninth() {
        let questions = Questions::new();
        assert!(asked(&questions, &[1, 1, 2, 2, 3, 3, 4], 4).await);
        assert!(!asked(&questions, &[1, 1, 2, 2, 3, 3, 4, 4], 5).await);
        assert!(asked(&questions, &[], 5).await);
    }
}
