use crate::infrastructure::http::byte_range_response::ByteRangeResponse;
use crate::infrastructure::http::http_client;
use crate::infrastructure::progress::download_reporter::DownloadReporter;
use anyhow::{Context, ensure};
use itertools::Itertools;
use reqwest::header::RANGE;
use std::collections::VecDeque;
use url::Url;

const MAX_RANGES_PER_REQUEST: usize = 250;

/// An inclusive byte range, `(from, to)`.
type ByteRange = (u64, u64);

/// The parts of a multi-range download, read one at a time with
/// [`BatchedRangeResponse::next_part`], in the order the ranges were given.
pub(super) struct BatchedRangeResponse<P: DownloadReporter> {
    url: Url,
    reporter: P,
    batches: VecDeque<Vec<ByteRange>>,
    current: Option<ByteRangeResponse<P>>,
    errored: bool,
}

impl<P: DownloadReporter> BatchedRangeResponse<P> {
    pub(crate) fn new(url: Url, ranges: Vec<ByteRange>, reporter: P) -> Self {
        Self {
            url,
            reporter,
            batches: split_into_batches(ranges, MAX_RANGES_PER_REQUEST)
                .expect("Something went wrong splitting byte ranges. Please report this as a bug")
                .into(),
            current: None,
            errored: false,
        }
    }

    /// The next part's body, or `None` once every range has been read.
    /// After an error every further call returns `None`.
    pub(crate) async fn next_part(&mut self) -> Option<anyhow::Result<Vec<u8>>> {
        if self.errored {
            return None;
        }

        loop {
            if let Some(current) = &mut self.current {
                match current.next_part().await {
                    Some(Ok(part)) => return Some(Ok(part)),
                    Some(Err(e)) => return self.fail(e),
                    None => self.current = None,
                }
            }

            let batch = self.batches.pop_front()?;
            match request(&self.url, &batch, &self.reporter).await {
                Ok(response) => self.current = Some(response),
                Err(e) => return self.fail(e),
            }
        }
    }

    fn fail(&mut self, e: anyhow::Error) -> Option<anyhow::Result<Vec<u8>>> {
        self.errored = true;
        self.current = None;
        Some(Err(e))
    }
}

/// Requests one batch.
async fn request<P: DownloadReporter>(
    url: &Url,
    batch: &[ByteRange],
    reporter: &P,
) -> anyhow::Result<ByteRangeResponse<P>> {
    let ranges = batch
        .iter()
        .map(|(from, to)| format!("{}-{}", from, to))
        .collect::<Vec<_>>()
        .join(", ");
    let request = http_client::get(url).header(RANGE, format!("bytes={}", ranges));
    let response = http_client::send(request, url)
        .await
        .with_context(|| format!("Failed to fetch range for {}", url))?;

    ByteRangeResponse::from_response(response, reporter.clone())
}

fn split_into_batches(ranges: Vec<ByteRange>, max: usize) -> anyhow::Result<Vec<Vec<ByteRange>>> {
    // Moving one range out of a full batch (below) must leave it at least 2.
    ensure!(
        max >= 3,
        "Cannot batch fewer than three ranges per request! Check max!"
    );
    ensure!(ranges.len() >= 2, "Cannot request fewer than two ranges!");

    let mut chunks = ranges
        .into_iter()
        .chunks(max)
        .into_iter()
        .map(|chunk| chunk.collect::<Vec<_>>())
        .collect::<Vec<_>>();

    // We cannot have just 1 range. If the last one happens to be one, we move one from the second last batch to the last batch, so that both have at least 2 ranges.
    if chunks.last().unwrap().len() == 1 {
        let last = chunks.pop().unwrap();
        let mut second_last = chunks.pop().unwrap();

        let moved = second_last.pop().unwrap();
        let new_last = vec![moved, last[0]];

        chunks.push(second_last);
        chunks.push(new_last);
    }

    Ok(chunks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranges(n: u64) -> Vec<ByteRange> {
        (0..n).map(|i| (i * 10, i * 10 + 9)).collect()
    }

    fn sizes(batches: &[Vec<ByteRange>]) -> Vec<usize> {
        batches.iter().map(Vec::len).collect()
    }

    #[test]
    fn up_to_the_limit_is_one_batch() {
        assert_eq!(sizes(&split_into_batches(ranges(2), 100).unwrap()), [2]);
        assert_eq!(sizes(&split_into_batches(ranges(100), 100).unwrap()), [100]);
    }

    #[test]
    fn over_the_limit_never_leaves_a_single_range() {
        assert_eq!(sizes(&split_into_batches(ranges(21), 20).unwrap()), [19, 2]);
        assert_eq!(
            sizes(&split_into_batches(ranges(41), 20).unwrap()),
            [20, 19, 2]
        );
        // The smallest allowed max: the batch a range is taken from keeps two.
        assert_eq!(sizes(&split_into_batches(ranges(4), 3).unwrap()), [2, 2]);
        assert_eq!(sizes(&split_into_batches(ranges(7), 3).unwrap()), [3, 2, 2]);
    }

    #[test]
    fn keeps_the_order() {
        let input = ranges(45);
        let flattened = split_into_batches(input.clone(), 20)
            .unwrap()
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        assert_eq!(flattened, input);
    }

    #[test]
    fn error_on_small_batch() {
        assert!(split_into_batches(ranges(1), 100).is_err());
        assert!(split_into_batches(ranges(2), 1).is_err());
        // With max 2, 3 ranges would split [2, 1] and end up [1, 2].
        assert!(split_into_batches(ranges(3), 2).is_err());
    }
}
