import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { invoke } from '@tauri-apps/api/core';
import BaselineForm from './components/BaselineForm';
import LiveDiagnostics from './components/LiveDiagnostics';
import './index.css';

interface TelemetryPayload {
  sector: string;
  averages: any;
  active_phase: string;
  recommendations: string[];
}

function App() {
  const [liveTelemetry, setLiveTelemetry] = useState<TelemetryPayload | null>(null);
  const [liveData, setLiveData] = useState<any>(null);
  const [historicalRecommendations, setHistoricalRecommendations] = useState<string[]>([]);

  const [tune, setTune] = useState({
    pressure_front: 28.0, pressure_rear: 28.0,
    gear_1: 2.89, gear_2: 1.99, gear_3: 1.49, gear_4: 1.16, gear_5: 0.94, gear_6: 0.78, gear_7: 0.65, gear_8: 0.58, gear_9: 0.53, gear_10: 0.50,
    final_drive: 3.50,
    camber_front: -1.0, camber_rear: -1.0,
    toe_front: 0.0, toe_rear: 0.0,
    caster: 5.0,
    arb_front: 30.0, arb_rear: 30.0,
    springs_front: 500.0, springs_rear: 500.0,
    ride_height_front: 5.0, ride_height_rear: 5.0,
    rebound_front: 10.0, rebound_rear: 10.0,
    bump_front: 8.0, bump_rear: 8.0,
    aero_front: 100.0, aero_rear: 200.0,
    brake_balance: 50.0, brake_pressure: 100.0,
    diff_accel_front: 50.0, diff_decel_front: 0.0,
    diff_accel_rear: 50.0, diff_decel_rear: 50.0,
    diff_center: 50.0,
    baseline_lap_time: 0.0,
    last_lap_time: 0.0,
    consecutive_redline_sectors: 0,
    current_phase: 'Clearance',
    discipline: 'TimeAttack',
  });

  const [bounds, setBounds] = useState({
    pressure_front_min: 15.0, pressure_front_max: 55.0,
    pressure_rear_min: 15.0, pressure_rear_max: 55.0,
    gear_1_min: 0.48, gear_1_max: 6.0,
    gear_2_min: 0.48, gear_2_max: 6.0,
    gear_3_min: 0.48, gear_3_max: 6.0,
    gear_4_min: 0.48, gear_4_max: 6.0,
    gear_5_min: 0.48, gear_5_max: 6.0,
    gear_6_min: 0.48, gear_6_max: 6.0,
    gear_7_min: 0.48, gear_7_max: 6.0,
    gear_8_min: 0.48, gear_8_max: 6.0,
    gear_9_min: 0.48, gear_9_max: 6.0,
    gear_10_min: 0.48, gear_10_max: 6.0,
    final_drive_min: 2.20, final_drive_max: 6.10,
    camber_front_min: -5.0, camber_front_max: 5.0,
    camber_rear_min: -5.0, camber_rear_max: 5.0,
    toe_front_min: -5.0, toe_front_max: 5.0,
    toe_rear_min: -5.0, toe_rear_max: 5.0,
    caster_min: 1.0, caster_max: 7.0,
    arb_front_min: 1.0, arb_front_max: 65.0,
    arb_rear_min: 1.0, arb_rear_max: 65.0,
    springs_front_min: 100.0, springs_front_max: 1500.0,
    springs_rear_min: 100.0, springs_rear_max: 1500.0,
    ride_height_front_min: 3.0, ride_height_front_max: 8.0,
    ride_height_rear_min: 3.0, ride_height_rear_max: 8.0,
    rebound_front_min: 1.0, rebound_front_max: 20.0,
    rebound_rear_min: 1.0, rebound_rear_max: 20.0,
    bump_front_min: 1.0, bump_front_max: 20.0,
    bump_rear_min: 1.0, bump_rear_max: 20.0,
    aero_front_min: 50.0, aero_front_max: 200.0,
    aero_rear_min: 50.0, aero_rear_max: 400.0,
    brake_balance_min: 0.0, brake_balance_max: 100.0,
    brake_pressure_min: 0.0, brake_pressure_max: 200.0,
    diff_accel_front_min: 0.0, diff_accel_front_max: 100.0,
    diff_decel_front_min: 0.0, diff_decel_front_max: 100.0,
    diff_accel_rear_min: 0.0, diff_accel_rear_max: 100.0,
    diff_decel_rear_min: 0.0, diff_decel_rear_max: 100.0,
    diff_center_min: 0.0, diff_center_max: 100.0,
  });

  const [metadata, setMetadata] = useState({
    drivetrain: 'AWD',
    gear_count: 6,
    unlocked_tuning: {
      can_tune_tires: true,
      can_tune_gearing: true,
      can_tune_alignment: true,
      can_tune_arbs: true,
      can_tune_springs: true,
      can_tune_damping: true,
      can_tune_aero_front: true,
      can_tune_aero_rear: true,
      can_tune_brakes: true,
      can_tune_diff: true,
    }
  });

  const [profileName, setProfileName] = useState('');
  const [selectedProfile, setSelectedProfile] = useState('');
  const [profiles, setProfiles] = useState<string[]>([]);
  const [toast, setToast] = useState<{msg: string, type: 'success'|'error'} | null>(null);

  const showToast = (msg: string, type: 'success'|'error') => {
    setToast({msg, type});
    setTimeout(() => setToast(null), 4000);
  };

  const fetchProfiles = async () => {
    try {
      const list: string[] = await invoke('list_profiles');
      setProfiles(list);
    } catch (e: any) {
      showToast(`Failed to load profiles: ${e}`, 'error');
    }
  };

  const handleSaveProfile = async () => {
    if (!profileName.trim()) {
      showToast("Please enter a profile name", 'error');
      return;
    }
    try {
      const savedPath = await invoke('save_profile', { 
        name: profileName, 
        data: { state: tune, bounds, metadata } 
      });
      fetchProfiles();
      setSelectedProfile(profileName);
      showToast(`Saved to ${savedPath}`, 'success');
    } catch (e: any) {
      showToast(`Save Failed: ${e}`, 'error');
    }
  };

  const handleLoadProfile = async () => {
    if (!selectedProfile) return;
    try {
      const data: any = await invoke('load_profile', { name: selectedProfile });
      setTune(data.state);
      setBounds(data.bounds);
      setMetadata(data.metadata);
      setProfileName(selectedProfile);
      showToast(`Loaded profile: ${selectedProfile}`, 'success');
    } catch (e: any) {
      showToast(`Load Failed: ${e}`, 'error');
    }
  };

  const handleTuneChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setTune({ ...tune, [e.target.name]: parseFloat(e.target.value) });
  };

  const handleBoundsChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setBounds({ ...bounds, [e.target.name]: parseFloat(e.target.value) });
  };

  const handleMetadataChange = (e: React.ChangeEvent<HTMLSelectElement | HTMLInputElement>) => {
    const { name, value } = e.target;
    setMetadata({ ...metadata, [name]: name === 'gear_count' ? parseInt(value) : value });
  };

  const handleUnlockChange = (key: string) => {
    setMetadata({
      ...metadata,
      unlocked_tuning: {
        ...metadata.unlocked_tuning,
        [key]: !metadata.unlocked_tuning[key as keyof typeof metadata.unlocked_tuning]
      }
    });
  };

  useEffect(() => {
    fetchProfiles();
    const unlistenSector = listen<TelemetryPayload>('telemetry_update', (event) => {
      setLiveTelemetry(event.payload);
      
      if (event.payload.recommendations && event.payload.recommendations.length > 0) {
        setHistoricalRecommendations(prev => {
          let newRecs = [...prev];
          for (const rec of event.payload.recommendations) {
            if (!newRecs.includes(rec)) {
              newRecs.unshift(rec);
            }
          }
          return newRecs.slice(0, 50);
        });
      }
    });
    const unlistenLive = listen<any>('telemetry_live', (event) => {
      setLiveData(event.payload);
    });
    return () => {
      unlistenSector.then(f => f());
      unlistenLive.then(f => f());
    };
  }, []);

  return (
    <div className="min-h-screen bg-neutral-950 text-neutral-200 font-sans p-6">
      <header className="mb-8 border-b border-neutral-800 pb-4 flex justify-between items-end">
        <div>
          <h1 className="text-3xl font-bold tracking-tight text-white">FTW Telemetry</h1>
          <p className="text-neutral-500">Forza Tuning Wizard</p>
        </div>
        
        {/* Profile Manager */}
        <div className="bg-neutral-900 border border-neutral-800 rounded-lg p-3 flex items-center space-x-4 shadow-sm">
          <div className="flex items-center space-x-2">
            <input 
              type="text" 
              placeholder="Profile Name" 
              value={profileName}
              onChange={(e) => setProfileName(e.target.value)}
              className="bg-neutral-950 border border-neutral-800 rounded px-3 py-1.5 text-sm text-white focus:outline-none focus:border-emerald-500 w-40"
            />
            <button 
              onClick={handleSaveProfile}
              className="bg-emerald-600/20 text-emerald-400 hover:bg-emerald-600 hover:text-white border border-emerald-500/30 px-3 py-1.5 rounded text-sm font-medium transition-colors"
            >
              Save
            </button>
          </div>
          <div className="w-px h-6 bg-neutral-700"></div>
          <div className="flex items-center space-x-2">
            <select 
              value={selectedProfile}
              onChange={(e) => setSelectedProfile(e.target.value)}
              className="bg-neutral-950 border border-neutral-800 rounded px-3 py-1.5 text-sm text-white focus:outline-none focus:border-emerald-500 w-48"
            >
              <option value="" disabled>Select Profile...</option>
              {profiles.map(p => (
                <option key={p} value={p}>{p}</option>
              ))}
            </select>
            <button 
              onClick={handleLoadProfile}
              disabled={!selectedProfile}
              className="bg-neutral-800 text-neutral-300 hover:bg-neutral-700 hover:text-white disabled:opacity-50 disabled:cursor-not-allowed border border-neutral-700 px-3 py-1.5 rounded text-sm font-medium transition-colors"
            >
              Load
            </button>
          </div>
        </div>
      </header>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
        <div className="lg:col-span-1 h-full flex flex-col space-y-6">
          
          <div className="bg-neutral-900 border border-neutral-800 rounded-xl p-6">
            <h2 className="text-lg font-semibold text-white mb-4">Vehicle Configuration</h2>
            
            <div className="grid grid-cols-2 gap-4 mb-6">
              <div>
                <label className="block text-xs text-neutral-500 uppercase mb-1">Drivetrain</label>
                <select 
                  name="drivetrain" 
                  value={metadata.drivetrain} 
                  onChange={handleMetadataChange}
                  className="w-full bg-neutral-950 border border-neutral-800 rounded-md px-3 py-2 text-white focus:outline-none focus:border-emerald-500 transition-colors"
                >
                  <option value="FWD">FWD</option>
                  <option value="RWD">RWD</option>
                  <option value="AWD">AWD</option>
                </select>
              </div>
              <div>
                <label className="block text-xs text-neutral-500 uppercase mb-1">
                  {metadata.gear_count === 0 ? "Final Drive Only" : "Gear Count"}
                </label>
                <input 
                  type="number" 
                  name="gear_count" 
                  min="0" max="10" 
                  value={metadata.gear_count} 
                  onChange={handleMetadataChange}
                  className="w-full bg-neutral-950 border border-neutral-800 rounded-md px-3 py-2 text-white focus:outline-none focus:border-emerald-500 transition-colors"
                />
              </div>
            </div>

            <div>
              <label className="block text-xs text-neutral-500 uppercase mb-3">Unlocked Upgrades</label>
              <div className="grid grid-cols-3 gap-2">
                {Object.entries(metadata.unlocked_tuning).map(([key, value]) => {
                  const label = key.replace('can_tune_', '').replace('_', ' ');
                  return (
                    <label key={key} className="flex items-center space-x-2 cursor-pointer group" onClick={(e) => { e.preventDefault(); handleUnlockChange(key); }}>
                      <div className={`w-4 h-4 rounded border flex items-center justify-center transition-colors ${value ? 'bg-emerald-500 border-emerald-500' : 'bg-neutral-950 border-neutral-700 group-hover:border-neutral-500'}`}>
                        {value && (
                          <svg className="w-3 h-3 text-white" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={3} d="M5 13l4 4L19 7" />
                          </svg>
                        )}
                      </div>
                      <span className={`text-xs capitalize ${value ? 'text-neutral-300' : 'text-neutral-600'}`}>{label}</span>
                    </label>
                  );
                })}
              </div>
            </div>
          </div>

          <BaselineForm 
            activePhase={liveTelemetry?.active_phase || 'Clearance'} 
            tune={tune} 
            bounds={bounds}
            metadata={metadata}
            onChangeTune={handleTuneChange} 
            onChangeBounds={handleBoundsChange}
          />
        </div>
        <div className="lg:col-span-1 border-l border-neutral-800/50 bg-neutral-900/50">
          <LiveDiagnostics 
            payload={liveTelemetry} 
            liveData={liveData} 
            historicalRecommendations={historicalRecommendations}
            onClearRecommendations={() => setHistoricalRecommendations([])}
          />
        </div>
      </div>

      {/* Toast Notification */}
      {toast && (
        <div className="fixed bottom-6 left-1/2 transform -translate-x-1/2 z-50 animate-fade-in">
          <div className={`px-6 py-3 rounded-lg shadow-2xl border flex items-center ${
            toast.type === 'success' 
              ? 'bg-emerald-900/90 border-emerald-500/50 text-emerald-100' 
              : 'bg-red-900/90 border-red-500/50 text-red-100'
          }`}>
            <span className="font-medium">{toast.msg}</span>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
