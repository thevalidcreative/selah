import { useCallback, useEffect, useState } from "react";

import { mediaUrl } from "@/lib/media";

/**
 * A URL a `<video>` or `<audio>` can play for a local file.
 *
 * The web engine on Linux (WebKitGTK) shows pictures from the `asset:`
 * protocol but refuses to play from it. When playing fails, the file is read
 * into memory and played from there; Windows and macOS never need to.
 */
export function usePlayableUrl(path: string): {
  src: string;
  onError: () => void;
} {
  const [failed, setFailed] = useState<string | null>(null);
  const [loaded, setLoaded] = useState<{ path: string; url: string } | null>(
    null,
  );

  useEffect(() => {
    if (failed !== path) {
      return undefined;
    }
    let url: string | undefined;
    let disposed = false;
    fetch(mediaUrl(path))
      .then((response) => response.blob())
      .then((blob) => {
        if (!disposed && blob.size > 0) {
          url = URL.createObjectURL(blob);
          setLoaded({ path, url });
        }
      })
      .catch(() => undefined);
    return () => {
      disposed = true;
      if (url) {
        URL.revokeObjectURL(url);
      }
    };
  }, [failed, path]);

  const onError = useCallback(() => setFailed(path), [path]);
  return {
    src: loaded?.path === path ? loaded.url : mediaUrl(path),
    onError,
  };
}
