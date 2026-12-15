import { Button, Typography } from '@douyinfe/semi-ui';
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { ShortcutService, ShortcutSnapshot } from '../shortcuts';

export type MonitorOperation = 'request' | 'open' | 'check';
type Result = 'checked' | 'opened' | 'requestFailed' | 'openFailed' | 'checkFailed';
type Attempt = { operation: MonitorOperation | 'silent'; recheckOnReturn: boolean };
type Binding = ShortcutSnapshot['bindings'][number];

const monitoredBindings = (snapshot: ShortcutSnapshot) =>
  snapshot.bindings.filter(({ target, status }) => {
    const trigger = target === 'launcher' ? snapshot.configuration.launcher : snapshot.configuration.actions[target];
    return (
      trigger?.kind === 'modifier_double_tap' &&
      (status === 'permission_required' || status === 'monitor_unavailable' || status === 'active')
    );
  });

// A keyboard layout or an unrelated chord can change without invalidating a monitoring operation.
const monitorChange = (current: ShortcutSnapshot | undefined, value: ShortcutSnapshot) => {
  const previous = new Map(current && monitoredBindings(current).map(({ target, status }) => [target, status]));
  const next = monitoredBindings(value);
  if (
    value.configuration.revision !== current?.configuration.revision ||
    previous.size !== next.length ||
    next.some(({ target }) => !previous.has(target))
  )
    return { replaced: true, recovered: [] };
  const changed = next.filter(({ target, status }) => previous.get(target) !== status);
  if (!changed.length) return undefined;
  return {
    replaced: false,
    recovered: changed.filter(({ status }) => status === 'active').map(({ target }) => target),
  };
};

/** Keep permission results and save responses on the same revision and runtime event clock. */
export const useShortcutMonitoring = (service: ShortcutService) => {
  const [snapshot, setSnapshot] = useState<ShortcutSnapshot>();
  const snapshotRef = useRef<ShortcutSnapshot | undefined>(undefined);
  const snapshotEpoch = useRef(0);
  const attempt = useRef<Attempt | undefined>(undefined);
  const [busy, setBusy] = useState<MonitorOperation>();
  const [result, setResult] = useState<Result>();
  const [recovered, setRecovered] = useState<string[]>([]);

  const acceptSnapshot = useCallback((value: ShortcutSnapshot, requestEpoch?: number, owner?: Attempt) => {
    const current = snapshotRef.current;
    if (
      current &&
      (value.configuration.revision < current.configuration.revision ||
        (value.configuration.revision === current.configuration.revision &&
          requestEpoch !== undefined &&
          requestEpoch < snapshotEpoch.current))
    )
      return false;
    snapshotRef.current = value;
    snapshotEpoch.current += 1;
    setSnapshot(value);

    const change = monitorChange(current, value);
    if (change) {
      const operation = attempt.current?.operation;
      if (change.replaced || attempt.current !== owner) {
        attempt.current = undefined;
        setBusy(undefined);
      }
      setResult(!change.replaced && (operation === 'request' || operation === 'check') ? 'checked' : undefined);
      setRecovered(change.recovered);
    }
    return true;
  }, []);

  const run = useCallback(
    async function perform(operation: Attempt['operation']) {
      const current = snapshotRef.current;
      if (!current) return;
      const rows = monitoredBindings(current);
      if (!rows.length) return;
      const running = attempt.current;
      if (running && operation === 'silent') {
        running.recheckOnReturn = true;
        return;
      }
      if (running && running.operation !== 'silent') return;
      if (operation !== 'silent') {
        setBusy(operation);
        setResult(undefined);
        if (running && operation === 'check') {
          // A user can ask for feedback while a silent check is already in flight.
          running.operation = 'check';
          return;
        }
      }
      const token: Attempt = { operation, recheckOnReturn: false };
      attempt.current = token;
      let epoch = snapshotEpoch.current;
      try {
        if (operation === 'open') {
          await service.openMonitorSettings();
          if (attempt.current === token) setResult('opened');
          return;
        }
        let value = await (operation === 'request' ? service.requestMonitorPermission() : service.recheckMonitor());
        if (attempt.current !== token) return;
        // A newer event updated unrelated fields while the command found a monitoring change.
        // Verify once without overwriting new labels. This also satisfies a queued return.
        if (epoch !== snapshotEpoch.current && monitorChange(current, value)) {
          token.recheckOnReturn = false;
          if (token.operation !== 'silent') {
            token.operation = 'check';
            setBusy('check');
          }
          epoch = snapshotEpoch.current;
          value = await service.recheckMonitor();
          if (attempt.current !== token) return;
        }
        const confirmed =
          epoch === snapshotEpoch.current ? acceptSnapshot(value, epoch, token) : !monitorChange(current, value);
        if (!confirmed) {
          setResult('checkFailed');
          return;
        }
        if (attempt.current !== token) return;
        const previouslyActive = rows.every(({ status }) => status === 'active');
        if (token.operation === 'silent') {
          const verified = previouslyActive ? undefined : 'checked';
          setResult((old) => (old === 'checkFailed' ? verified : old));
        } else {
          if (previouslyActive) setRecovered(rows.map(({ target }) => target));
          setResult('checked');
        }
      } catch {
        if (attempt.current !== token) return;
        if (operation === 'open') setResult('openFailed');
        else setResult(token.operation === 'request' ? 'requestFailed' : 'checkFailed');
      } finally {
        if (attempt.current === token) {
          attempt.current = undefined;
          setBusy(undefined);
          if (token.recheckOnReturn && document.visibilityState !== 'hidden') void perform('silent');
        }
      }
    },
    [acceptSnapshot, service],
  );

  useEffect(() => {
    let disposed = false;
    let scheduled = false;
    const onReturn = () => {
      if (scheduled || document.visibilityState === 'hidden') return;
      scheduled = true;
      queueMicrotask(() => {
        scheduled = false;
        if (!disposed && document.visibilityState !== 'hidden') void run('silent');
      });
    };
    window.addEventListener('focus', onReturn);
    document.addEventListener('visibilitychange', onReturn);
    return () => {
      disposed = true;
      attempt.current = undefined;
      window.removeEventListener('focus', onReturn);
      document.removeEventListener('visibilitychange', onReturn);
    };
  }, [run]);

  const bindings = useMemo(() => (snapshot ? monitoredBindings(snapshot) : []), [snapshot]);
  return { snapshot, snapshotRef, snapshotEpoch, acceptSnapshot, run, recovery: { bindings, busy, result, recovered } };
};

interface RecoveryProps {
  launcher?: boolean;
  disabled: boolean;
  onAction: (operation: MonitorOperation) => void;
  recovery: {
    bindings: Binding[];
    busy?: MonitorOperation;
    result?: Result;
    recovered: string[];
  };
}

export const ShortcutMonitorRecovery = ({
  launcher = false,
  disabled,
  onAction,
  recovery: { bindings, busy, result, recovered },
}: RecoveryProps) => {
  const { t } = useTranslation();
  const group = bindings.filter(({ target }) => (target === 'launcher') === launcher);
  // A failed refresh of healthy bindings needs a retry, without implying lost permission.
  const retry = (result === 'checkFailed' || busy === 'check') && bindings.every(({ status }) => status === 'active');
  const issue = retry ? group[0] : group.find(({ status }) => status !== 'active');
  const permission = group.some(({ status }) => status === 'permission_required');
  const active = group.some(({ target }) => recovered.includes(target));
  const focused = useRef<{ element: HTMLElement; target: string } | undefined>(undefined);
  useLayoutEffect(() => {
    const previous = focused.current;
    if (!previous || previous.element.isConnected) return;
    focused.current = undefined;
    if (document.activeElement !== document.body || !document.hasFocus() || document.visibilityState === 'hidden')
      return;
    for (const target of [previous.target, ...group.map((row) => row.target)]) {
      const control = document.getElementById(`shortcut-edit-${target}`);
      if (control && !control.matches(':disabled, [aria-disabled="true"]')) {
        control.focus({ preventScroll: true });
        break;
      }
    }
  });

  if (!issue && !active) return null;
  const feedback = !issue
    ? 'active'
    : (busy ??
      (result === 'checked'
        ? permission
          ? 'permissionRequired'
          : 'monitorUnavailable'
        : !permission && (result === 'opened' || result === 'openFailed')
          ? undefined
          : result));
  const heading = launcher ? 'settings-shortcuts-heading' : 'shortcut-actions-heading';
  const button = (operation: MonitorOperation, label: string) => (
    <Button size="small" aria-describedby={heading} disabled={disabled || !!busy} onClick={() => onAction(operation)}>
      {label}
    </Button>
  );
  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-col gap-1" role="status" aria-live="polite" aria-atomic="true">
        {feedback ? (
          <Typography.Text
            type={feedback.endsWith('Failed') ? 'danger' : feedback === 'active' ? 'success' : undefined}
          >
            {t(`settings.shortcuts.monitor.${feedback}`)}
          </Typography.Text>
        ) : null}
        {!feedback && permission ? (
          <Typography.Text>{t('settings.shortcuts.permissionDescription')}</Typography.Text>
        ) : null}
        {issue?.status === 'monitor_unavailable' ? (
          <Typography.Text>{t('settings.shortcuts.monitor.unavailable')}</Typography.Text>
        ) : null}
      </div>
      {permission ? (
        <div className="flex flex-col gap-1">
          <Typography.Text size="small">{t('settings.shortcuts.monitor.path')}</Typography.Text>
          <Typography.Text size="small">{t('settings.shortcuts.monitor.return')}</Typography.Text>
          {result ? <Typography.Text size="small">{t('settings.shortcuts.monitor.repair')}</Typography.Text> : null}
        </div>
      ) : null}
      {issue ? (
        <fieldset
          aria-labelledby={heading}
          className="shortcut-monitor-actions m-0 min-w-0 flex flex-wrap gap-2 border-0 p-0"
          onFocusCapture={(event) => {
            focused.current = { element: event.target, target: issue.target };
          }}
          onBlurCapture={(event) => {
            if (event.relatedTarget || !event.target.matches(':disabled')) focused.current = undefined;
          }}
        >
          {permission ? button('request', t('settings.shortcuts.permission')) : null}
          {permission ? button('open', t('settings.shortcuts.monitor.openSettings')) : null}
          {button('check', t('settings.shortcuts.monitor.checkAgain'))}
        </fieldset>
      ) : null}
    </div>
  );
};
