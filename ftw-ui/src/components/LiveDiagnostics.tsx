interface LiveDiagnosticsProps {
  payload: any | null;
  liveData: any | null;
  historicalRecommendations: string[];
  onClearRecommendations: () => void;
}

export default function LiveDiagnostics({ payload, liveData, historicalRecommendations, onClearRecommendations }: LiveDiagnosticsProps) {
  if (!payload && !liveData) {
    return (
      <div className="h-64 flex flex-col items-center justify-center text-neutral-500 bg-neutral-900/50 rounded-xl border border-neutral-800/50">
        <svg className="w-8 h-8 mb-3 animate-pulse text-neutral-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M13 10V3L4 14h7v7l9-11h-7z" />
        </svg>
        <span className="font-medium">Waiting for telemetry stream...</span>
        <span className="text-xs text-neutral-600 mt-1">Listening on UDP port 10001 (Dash format required)</span>
      </div>
    );
  }

  const sector = payload?.sector || "---";
  const averages = payload?.averages || {};
  const phase = averages.detected_phase || "---";
  
  const speed = liveData?.speed || averages.speed || 0;
  const rpm = liveData?.current_engine_rpm || averages.current_engine_rpm || 0;
  const lat_g = liveData?.acceleration_x || averages.acceleration_x || 0;

  return (
    <div className="bg-neutral-900/40 rounded-xl p-6 border border-neutral-800/50 relative overflow-hidden">
      <div className="absolute top-0 right-0 p-4 flex items-center space-x-2">
        <div className="flex space-x-1">
          <div className="w-1.5 h-1.5 rounded-full bg-emerald-500 animate-pulse"></div>
          <div className="w-1.5 h-1.5 rounded-full bg-emerald-500 animate-pulse" style={{ animationDelay: '0.2s' }}></div>
          <div className="w-1.5 h-1.5 rounded-full bg-emerald-500 animate-pulse" style={{ animationDelay: '0.4s' }}></div>
        </div>
        <span className="text-[10px] font-mono text-emerald-500 uppercase tracking-widest">Live</span>
      </div>

      <h2 className="text-xl font-semibold mb-6 flex items-center text-white">
        Live Diagnostics
        <span className="text-xs font-mono bg-neutral-800 px-2 py-1 rounded text-neutral-400 ml-4 border border-neutral-700">SECTOR {sector}</span>
      </h2>
      
      <div className="grid grid-cols-2 md:grid-cols-4 gap-4 mb-2">
        <div>
          <div className="text-[10px] text-neutral-500 uppercase tracking-wider mb-1 font-medium">Speed</div>
          <div className="text-3xl font-light text-white font-mono">{(speed * 3.6).toFixed(0)} <span className="text-sm text-neutral-600 font-sans">km/h</span></div>
        </div>
        <div>
          <div className="text-[10px] text-neutral-500 uppercase tracking-wider mb-1 font-medium">Engine</div>
          <div className="text-3xl font-light text-white font-mono">{rpm.toFixed(0)} <span className="text-sm text-neutral-600 font-sans">rpm</span></div>
        </div>
        <div>
          <div className="text-[10px] text-neutral-500 uppercase tracking-wider mb-1 font-medium">Lateral G</div>
          <div className="text-3xl font-light text-white font-mono">{Math.abs(lat_g).toFixed(2)} <span className="text-sm text-neutral-600 font-sans">g</span></div>
        </div>
        <div>
          <div className="text-[10px] text-neutral-500 uppercase tracking-wider mb-1 font-medium">Corner Phase</div>
          <div className="text-lg font-medium text-emerald-400 mt-2">{phase}</div>
        </div>
      </div>

      <div className="mt-8 border-t border-neutral-800/50 pt-6 flex flex-col h-[calc(100%-250px)]">
        <div className="flex items-center justify-between mb-4">
          <h3 className="text-sm font-semibold text-neutral-400 uppercase tracking-wider flex items-center">
            <svg className="w-4 h-4 mr-2 text-emerald-500" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" />
            </svg>
            Tuning Suggestions
          </h3>
          {historicalRecommendations.length > 0 && (
            <button 
              onClick={onClearRecommendations}
              className="text-neutral-500 hover:text-red-400 transition-colors p-1"
              title="Clear Suggestions"
            >
              <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
              </svg>
            </button>
          )}
        </div>
        
        <div className="space-y-3 flex-1 overflow-y-auto pr-2 custom-scrollbar">
          {historicalRecommendations.length === 0 ? (
            <div className="h-full flex items-center justify-center text-neutral-600 text-sm italic py-10">
              No suggestions yet. Complete a track sector to analyze setup...
            </div>
          ) : (
            historicalRecommendations.map((rec: string, idx: number) => (
              <div key={idx} className="bg-neutral-950/50 border border-neutral-800 rounded-lg p-4 flex items-start animate-fade-in">
                <div className="w-1.5 h-1.5 rounded-full bg-emerald-500 mt-2 mr-3 shrink-0 shadow-[0_0_8px_rgba(16,185,129,0.5)]"></div>
                <p className="text-sm text-neutral-300 leading-relaxed font-medium">
                  {rec.replace("Recommendation: ", "")}
                </p>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
