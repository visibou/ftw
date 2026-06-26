import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

export default function BaselineForm({ 
  activePhase, 
  tune, 
  bounds,
  metadata,
  onChangeTune,
  onChangeBounds
}: { 
  activePhase: string, 
  tune: any, 
  bounds: any,
  metadata: any,
  onChangeTune: (e: React.ChangeEvent<HTMLInputElement>) => void,
  onChangeBounds: (e: React.ChangeEvent<HTMLInputElement>) => void
}) {
  const [activeTab, setActiveTab] = useState('Tires');

  const tabs = ['Tires', 'Gearing', 'Alignment', 'ARBs', 'Springs', 'Damping', 'Aero', 'Brake', 'Diff'];

  const handleSave = () => {
    invoke('update_tune_state', { newState: tune, newBounds: bounds, newMetadata: metadata });
  };

  const renderTripleInput = (label: string, name: string, minName: string, maxName: string, step: string) => (
    <div className="grid grid-cols-3 gap-2 items-center mb-3">
      <div className="col-span-3 text-sm text-neutral-400 mb-1">{label}</div>
      <div>
        <label className="text-[10px] text-neutral-500 uppercase block mb-1">Current</label>
        <input type="number" step={step} name={name} value={tune[name]} onChange={onChangeTune} className="w-full bg-neutral-950 border border-neutral-800 rounded-md px-2 py-1.5 text-white focus:outline-none focus:border-emerald-500 transition-colors" />
      </div>
      <div>
        <label className="text-[10px] text-neutral-500 uppercase block mb-1">Min</label>
        <input type="number" step={step} name={minName} value={bounds[minName]} onChange={onChangeBounds} className="w-full bg-neutral-950 border border-neutral-800 rounded-md px-2 py-1.5 text-white focus:outline-none focus:border-emerald-500 transition-colors" />
      </div>
      <div>
        <label className="text-[10px] text-neutral-500 uppercase block mb-1">Max</label>
        <input type="number" step={step} name={maxName} value={bounds[maxName]} onChange={onChangeBounds} className="w-full bg-neutral-950 border border-neutral-800 rounded-md px-2 py-1.5 text-white focus:outline-none focus:border-emerald-500 transition-colors" />
      </div>
    </div>
  );

  const isLocked = (category: string) => {
    if (category === 'Aero') {
      return !metadata.unlocked_tuning.can_tune_aero_front && !metadata.unlocked_tuning.can_tune_aero_rear;
    }
    const keyMap: Record<string, string> = {
      'Tires': 'can_tune_tires',
      'Gearing': 'can_tune_gearing',
      'Alignment': 'can_tune_alignment',
      'ARBs': 'can_tune_arbs',
      'Springs': 'can_tune_springs',
      'Damping': 'can_tune_damping',
      'Brake': 'can_tune_brakes',
      'Diff': 'can_tune_diff'
    };
    return !metadata.unlocked_tuning[keyMap[category]];
  };

  const renderLockedOverlay = () => (
    <div className="absolute inset-0 bg-neutral-900/80 backdrop-blur-sm z-10 flex items-center justify-center rounded-lg">
      <div className="text-center">
        <svg className="w-8 h-8 text-neutral-500 mx-auto mb-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
        </svg>
        <div className="text-neutral-400 font-medium">Category Locked</div>
        <div className="text-xs text-neutral-500 mt-1">(Upgrade Required)</div>
      </div>
    </div>
  );

  return (
    <div className="bg-neutral-900 border border-neutral-800 rounded-xl p-6 flex flex-col h-full relative">
      <div className="flex justify-between items-center mb-6">
        <h2 className="text-xl font-semibold text-white">Setup Tuning</h2>
        <div className="text-right">
          <span className="text-[10px] text-neutral-500 uppercase tracking-wider block">Active Phase</span>
          <div className="text-sm font-medium text-emerald-400">{activePhase}</div>
        </div>
      </div>
      
      <div className="flex space-x-2 border-b border-neutral-800 mb-6 overflow-x-auto pb-2 scrollbar-hide">
        {tabs.map(tab => {
          const locked = isLocked(tab);
          return (
            <button 
              key={tab}
              onClick={() => setActiveTab(tab)}
              className={`whitespace-nowrap px-3 py-1.5 text-sm rounded-md transition-colors ${activeTab === tab ? 'bg-neutral-800 text-white font-medium' : 'text-neutral-400 hover:text-white'} ${locked ? 'opacity-50' : ''}`}
            >
              {tab} {locked && '🔒'}
            </button>
          )
        })}
      </div>
      
      <div className="flex-1 overflow-y-auto pr-2 space-y-2 max-h-[60vh] relative min-h-[200px]">
        {isLocked(activeTab) && renderLockedOverlay()}
        
        <div className={isLocked(activeTab) ? 'opacity-20 pointer-events-none' : ''}>
          {activeTab === 'Tires' && (
            <div>
              {renderTripleInput('Front Pressure (psi)', 'pressure_front', 'pressure_front_min', 'pressure_front_max', '0.5')}
              {renderTripleInput('Rear Pressure (psi)', 'pressure_rear', 'pressure_rear_min', 'pressure_rear_max', '0.5')}
            </div>
          )}
          {activeTab === 'Gearing' && (
            <div>
              {renderTripleInput('Final Drive', 'final_drive', 'final_drive_min', 'final_drive_max', '0.01')}
              {Array.from({ length: metadata.gear_count }, (_, i) => i + 1).map(gear => (
                <div key={gear}>
                  {renderTripleInput(`Gear ${gear}`, `gear_${gear}`, `gear_${gear}_min`, `gear_${gear}_max`, '0.01')}
                </div>
              ))}
            </div>
          )}
          {activeTab === 'Alignment' && (
            <div>
              {renderTripleInput('Front Camber (°)', 'camber_front', 'camber_front_min', 'camber_front_max', '0.1')}
              {renderTripleInput('Rear Camber (°)', 'camber_rear', 'camber_rear_min', 'camber_rear_max', '0.1')}
              {renderTripleInput('Front Toe (°)', 'toe_front', 'toe_front_min', 'toe_front_max', '0.1')}
              {renderTripleInput('Rear Toe (°)', 'toe_rear', 'toe_rear_min', 'toe_rear_max', '0.1')}
              {renderTripleInput('Front Caster (°)', 'caster', 'caster_min', 'caster_max', '0.1')}
            </div>
          )}
          {activeTab === 'ARBs' && (
            <div>
              {renderTripleInput('Front ARB', 'arb_front', 'arb_front_min', 'arb_front_max', '1')}
              {renderTripleInput('Rear ARB', 'arb_rear', 'arb_rear_min', 'arb_rear_max', '1')}
            </div>
          )}
          {activeTab === 'Springs' && (
            <div>
              {renderTripleInput('Front Springs (lb/in)', 'springs_front', 'springs_front_min', 'springs_front_max', '10')}
              {renderTripleInput('Rear Springs (lb/in)', 'springs_rear', 'springs_rear_min', 'springs_rear_max', '10')}
              {renderTripleInput('Front Ride Height (in)', 'ride_height_front', 'ride_height_front_min', 'ride_height_front_max', '0.1')}
              {renderTripleInput('Rear Ride Height (in)', 'ride_height_rear', 'ride_height_rear_min', 'ride_height_rear_max', '0.1')}
            </div>
          )}
          {activeTab === 'Damping' && (
            <div>
              {renderTripleInput('Front Rebound', 'rebound_front', 'rebound_front_min', 'rebound_front_max', '0.1')}
              {renderTripleInput('Rear Rebound', 'rebound_rear', 'rebound_rear_min', 'rebound_rear_max', '0.1')}
              {renderTripleInput('Front Bump', 'bump_front', 'bump_front_min', 'bump_front_max', '0.1')}
              {renderTripleInput('Rear Bump', 'bump_rear', 'bump_rear_min', 'bump_rear_max', '0.1')}
            </div>
          )}
          {activeTab === 'Aero' && (
            <div>
              <div className={!metadata.unlocked_tuning.can_tune_aero_front ? 'opacity-20 pointer-events-none' : ''}>
                {renderTripleInput('Front Aero (lb)', 'aero_front', 'aero_front_min', 'aero_front_max', '1')}
              </div>
              <div className={!metadata.unlocked_tuning.can_tune_aero_rear ? 'opacity-20 pointer-events-none' : ''}>
                {renderTripleInput('Rear Aero (lb)', 'aero_rear', 'aero_rear_min', 'aero_rear_max', '1')}
              </div>
            </div>
          )}
          {activeTab === 'Brake' && (
            <div>
              {renderTripleInput('Brake Balance (%)', 'brake_balance', 'brake_balance_min', 'brake_balance_max', '1')}
              {renderTripleInput('Brake Pressure (%)', 'brake_pressure', 'brake_pressure_min', 'brake_pressure_max', '1')}
            </div>
          )}
          {activeTab === 'Diff' && (
            <div>
              {(metadata.drivetrain === 'FWD' || metadata.drivetrain === 'AWD') && (
                <>
                  {renderTripleInput('Front Accel (%)', 'diff_accel_front', 'diff_accel_front_min', 'diff_accel_front_max', '1')}
                  {renderTripleInput('Front Decel (%)', 'diff_decel_front', 'diff_decel_front_min', 'diff_decel_front_max', '1')}
                </>
              )}
              {(metadata.drivetrain === 'RWD' || metadata.drivetrain === 'AWD') && (
                <>
                  {renderTripleInput('Rear Accel (%)', 'diff_accel_rear', 'diff_accel_rear_min', 'diff_accel_rear_max', '1')}
                  {renderTripleInput('Rear Decel (%)', 'diff_decel_rear', 'diff_decel_rear_min', 'diff_decel_rear_max', '1')}
                </>
              )}
              {metadata.drivetrain === 'AWD' && (
                renderTripleInput('Center Balance (%)', 'diff_center', 'diff_center_min', 'diff_center_max', '1')
              )}
            </div>
          )}
        </div>
      </div>

      <div className="pt-6 mt-4 border-t border-neutral-800">
        <button 
          onClick={handleSave}
          className="w-full bg-emerald-600 hover:bg-emerald-500 text-white font-medium py-3 px-4 rounded-lg transition-colors shadow-lg shadow-emerald-900/20"
        >
          Save Setup
        </button>
      </div>
    </div>
  );
}
