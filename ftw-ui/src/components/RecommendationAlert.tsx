import { motion } from 'framer-motion';
import { AlertTriangle } from 'lucide-react';

export default function RecommendationAlert({ message }: { message: string }) {
  return (
    <motion.div
      initial={{ opacity: 0, y: 50, scale: 0.9 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      exit={{ opacity: 0, scale: 0.9, y: 20 }}
      transition={{ type: "spring", stiffness: 400, damping: 25 }}
      className="fixed bottom-6 right-6 max-w-sm bg-neutral-900 border border-amber-500/30 shadow-2xl shadow-amber-900/20 rounded-xl p-4 flex items-start space-x-3 z-50"
    >
      <div className="bg-amber-500/20 p-2 rounded-lg shrink-0 mt-0.5">
        <AlertTriangle className="w-5 h-5 text-amber-400" />
      </div>
      <div>
        <h4 className="text-sm font-semibold text-white mb-1">Tuning Insight</h4>
        <p className="text-sm text-neutral-300 leading-relaxed">{message}</p>
      </div>
    </motion.div>
  );
}
