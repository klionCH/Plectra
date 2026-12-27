use serde::{Serialize, Serializer, ser::SerializeStruct};

pub type Result<T> = std::result::Result<T, Error>;

/// Messages are shown to the user: they say what happened and what to do next.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("That address isn’t valid. Enter it like https://cloud.example.com.")]
    InvalidAddress,
    #[error("No Nextcloud was found at that address. Check it and try again.")]
    NotNextcloud,
    #[error(
        "Can’t reach your Nextcloud. Check that it is on and that you are on the same network."
    )]
    Unreachable(#[source] reqwest::Error),
    #[error("Lyrics couldn’t be looked up. Check your internet connection and try again.")]
    LyricsLookup(#[source] reqwest::Error),
    #[error("This server uses a certificate your device doesn’t trust.")]
    UntrustedCertificate { fingerprint: String },
    #[error("Nextcloud no longer accepts this sign-in. Sign out, then sign in again.")]
    Unauthorized,
    #[error("Signing in took too long. Try again.")]
    SignInExpired,
    #[error("Signing in was cancelled.")]
    SignInCancelled,
    #[error("The scan was stopped. Scan again to update your library.")]
    ScanStopped,
    #[error(
        "The playlist couldn’t be saved there. Check that the card is still there and try again."
    )]
    ExportFailed(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("You are not signed in.")]
    SignedOut,
    #[error("Choose your music folder first.")]
    NoMusicFolder,
    #[error("“{path}” is no longer on your Nextcloud. Scan again to update your library.")]
    NotFound { path: String },
    /// The file on Nextcloud is not in the state that a change expected.
    #[error("The file was changed somewhere else, so your change wasn’t saved. Try again.")]
    Conflict,
    #[error(
        "This playlist was changed somewhere else, so your change wasn’t saved. You now see the latest version."
    )]
    PlaylistChanged,
    #[error("There is already a playlist called “{name}”. Choose another name.")]
    PlaylistExists { name: String },
    #[error("The playlist “{name}” is no longer on your Nextcloud.")]
    PlaylistGone { name: String },
    #[error("This name can’t be used. Leave out < > : \" / \\ | ? * and dots at the start or end.")]
    InvalidPlaylistName,
    #[error("There are no songs in that file. Choose a playlist that ends in .m3u or .m3u8.")]
    NoSongsInFile,
    #[error("A song is no longer in your library. Scan again and retry.")]
    SongGone,
    #[error("Nextcloud answered with an error ({status}). Try again in a moment.")]
    Server { status: u16 },
    #[error("Nextcloud sent an answer this app doesn’t understand. Try again in a moment.")]
    UnexpectedAnswer(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error(
        "Your sign-in couldn’t be read from or saved to the system keychain. Unlock it and try again."
    )]
    Keychain(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error(
        "The library on this device couldn’t be read or saved. Check for free space and restart the app."
    )]
    Storage(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Something went wrong inside the app. Restart it and try again.")]
    Internal(#[source] Box<dyn std::error::Error + Send + Sync>),
}

/// Lets the interface react to an error without comparing messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorKind {
    UntrustedCertificate,
    Unreachable,
    Unauthorized,
    Cancelled,
    Other,
}

impl Error {
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::UntrustedCertificate { .. } => ErrorKind::UntrustedCertificate,
            Self::Unreachable(_) => ErrorKind::Unreachable,
            Self::Unauthorized => ErrorKind::Unauthorized,
            Self::SignInCancelled | Self::ScanStopped => ErrorKind::Cancelled,
            _ => ErrorKind::Other,
        }
    }

    pub(crate) fn unexpected(cause: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Self {
        Self::UnexpectedAnswer(cause.into())
    }

    fn fingerprint(&self) -> Option<&str> {
        match self {
            Self::UntrustedCertificate { fingerprint } => Some(fingerprint),
            _ => None,
        }
    }
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let mut fields = serializer.serialize_struct("Error", 3)?;
        fields.serialize_field("kind", &self.kind())?;
        fields.serialize_field("message", &self.to_string())?;
        fields.serialize_field("fingerprint", &self.fingerprint())?;
        fields.end()
    }
}

impl From<rusqlite::Error> for Error {
    fn from(cause: rusqlite::Error) -> Self {
        Self::Storage(cause.into())
    }
}

impl From<tokio::task::JoinError> for Error {
    fn from(cause: tokio::task::JoinError) -> Self {
        Self::Internal(cause.into())
    }
}
