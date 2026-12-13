// Windows 原生 SMTC 媒体信息、真实歌曲专辑封面拉取与播放暂停控制

use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Storage::Streams::DataReader;

#[derive(Clone, Debug, Default)]
pub struct MediaInfo {
    pub title: String,
    pub is_playing: bool,
    pub cover_bytes: Option<Vec<u8>>,
}

/// 查询当前活跃系统媒体会话的曲名、播放状态；仅当曲名变化时才拉取专辑封面字节，避免重复 IO
pub fn query_current_media(last_title: &str) -> Option<MediaInfo> {
    let mgr = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .ok()?
        .get()
        .ok()?;
    let session = mgr.GetCurrentSession().ok()?;

    let is_playing = session
        .GetPlaybackInfo()
        .ok()
        .and_then(|info| info.PlaybackStatus().ok())
        .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);

    let props = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
    let title = props.Title().ok().map(|h| h.to_string_lossy()).unwrap_or_default();

    let cover_bytes = if !title.is_empty() && title != last_title {
        read_thumbnail_bytes(&props)
    } else {
        None
    };

    Some(MediaInfo { title, is_playing, cover_bytes })
}

fn read_thumbnail_bytes(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<Vec<u8>> {
    let thumb_ref = props.Thumbnail().ok()?;
    let stream = thumb_ref.OpenReadAsync().ok()?.get().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > 4 * 1024 * 1024 {
        return None;
    }
    let reader = DataReader::CreateDataReader(&stream).ok()?;
    let loaded = reader.LoadAsync(size as u32).ok()?.get().ok()?;
    let mut bytes = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    Some(bytes)
}

/// 切换当前媒体播放器的播放 / 暂停状态
pub fn toggle_play_pause() {
    let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync() else {
        return;
    };
    let Ok(mgr) = op.get() else {
        return;
    };
    if let Ok(session) = mgr.GetCurrentSession() {
        if let Ok(toggle_op) = session.TryTogglePlayPauseAsync() {
            let _ = toggle_op.get();
        }
    }
}
