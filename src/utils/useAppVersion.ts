import { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';

export function useAppVersion(): string {
  const [version, setVersion] = useState<string>('1.0.0');

  useEffect(() => {
    let active = true;
    getVersion()
      .then((v) => {
        if (active && v) setVersion(v);
      })
      .catch(() => {
        if (active) setVersion('1.0.0');
      });
    return () => {
      active = false;
    };
  }, []);

  return version;
}
